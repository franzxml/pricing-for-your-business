use crate::models::{Bundle, Menu, Promotion, Recommendation, Sale, SawResult, SawRun};
use crate::services::pricing;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

#[derive(Serialize)]
pub struct Bestseller {
    pub name: String,
    pub quantity: u64,
}
#[derive(Serialize)]
pub struct Review {
    pub name: String,
    pub margin: Option<Decimal>,
    pub reason: String,
}
#[derive(Serialize)]
pub struct SaleRow {
    pub name: String,
    pub date: Date,
    pub quantity: u32,
    pub price: Option<Decimal>,
    pub revenue: Option<Decimal>,
    pub notes: String,
}
#[derive(Serialize)]
pub struct Dashboard {
    pub years: Vec<i16>,
    pub menu_count: usize,
    pub average_margin: Option<Decimal>,
    pub below_target: usize,
    pub recommendations: usize,
    pub revenue: Option<Decimal>,
    pub profit: Option<Decimal>,
    pub sold: u64,
    pub bundles: usize,
    pub promotions: usize,
    pub bestsellers: Vec<Bestseller>,
    pub reviews: Vec<Review>,
    pub sales: Vec<SaleRow>,
}

fn matches(date: Date, year: Option<i16>, month: Option<i8>) -> bool {
    year.is_none_or(|y| date.year() == y) && month.is_none_or(|m| date.month() == m)
}

pub async fn calculate(year: Option<i16>, month: Option<i8>) -> laravel::Result<Dashboard> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let all_sales = Sale::query().order_by(Sale::sold_on.desc()).get().await?;
    let bundles = Bundle::query().get().await?;
    let promotions = Promotion::query().get().await?;
    let runs = SawRun::query().order_by(SawRun::id.desc()).get().await?;
    let mut years = BTreeSet::new();
    for sale in &all_sales {
        years.insert(sale.sold_on.year());
    }
    for bundle in &bundles {
        years.insert(bundle.created_at.in_tz("Asia/Jakarta")?.date().year());
    }
    for promotion in &promotions {
        years.insert(promotion.created_at.in_tz("Asia/Jakarta")?.date().year());
    }
    for run in &runs {
        years.insert(run.created_at.in_tz("Asia/Jakarta")?.date().year());
    }
    let mut totals: HashMap<u64, u64> = HashMap::new();
    let mut revenue = Some(Decimal::from(0));
    let mut total_cost = Some(Decimal::from(0));
    let mut sale_rows = Vec::new();
    for sale in all_sales.iter().filter(|s| matches(s.sold_on, year, month)) {
        let Some(menu) = menus.iter().find(|m| m.id == sale.menu_id) else {
            continue;
        };
        let qty = Decimal::from(i64::from(sale.quantity));
        let row_revenue = sale.recorded_price.as_ref().map(|price| (price * &qty).round(2));
        revenue = revenue.zip(row_revenue.clone()).map(|(sum, amount)| &sum + &amount);
        total_cost = total_cost
            .zip(sale.recorded_cost.as_ref().map(|cost| (cost * &qty).round(2)))
            .map(|(sum, amount)| &sum + &amount);
        *totals.entry(menu.id).or_default() += u64::from(sale.quantity);
        sale_rows.push(SaleRow {
            name: menu.name.clone(),
            date: sale.sold_on,
            quantity: sale.quantity,
            price: sale.recorded_price.clone(),
            revenue: row_revenue,
            notes: sale.notes.clone().unwrap_or_default(),
        });
    }
    let profit = revenue.as_ref().zip(total_cost.as_ref()).map(|(r, c)| (r - c).round(2));
    let filtered_menus: Vec<&Menu> = menus
        .iter()
        .filter(|m| (year.is_none() && month.is_none()) || totals.contains_key(&m.id))
        .collect();
    let mut margin_sum = Decimal::from(0);
    let mut margin_count = 0i64;
    let mut below_target = 0usize;
    let mut reviews = Vec::new();
    for menu in &filtered_menus {
        let (_, cost) = pricing::details(menu).await?;
        let margin = pricing::actual_margin(cost.as_ref(), &menu.selling_price);
        if let Some(ref value) = margin {
            margin_sum = &margin_sum + value;
            margin_count += 1;
        }
        let missing = cost.as_ref().is_none_or(|c| c <= &Decimal::from(0)) || menu.selling_price <= Decimal::from(0);
        let low = !missing && margin.as_ref().is_some_and(|m| m < &menu.target_margin);
        if low {
            below_target += 1;
        }
        if missing || low {
            reviews.push(Review {
                name: menu.name.clone(),
                margin,
                reason: if missing {
                    "HPP / Harga Jual belum valid".into()
                } else {
                    "Di bawah target".into()
                },
            });
        }
    }
    reviews.sort_by(|a, b| {
        (a.reason != "Di bawah target")
            .cmp(&(b.reason != "Di bawah target"))
            .then_with(|| a.margin.cmp(&b.margin))
            .then_with(|| a.name.cmp(&b.name))
    });
    reviews.truncate(6);
    let average_margin = (margin_count > 0).then(|| (&margin_sum / Decimal::from(margin_count)).round(1));
    let mut bestsellers: Vec<Bestseller> = totals
        .iter()
        .filter_map(|(id, qty)| {
            menus.iter().find(|m| m.id == *id).map(|menu| Bestseller {
                name: menu.name.clone(),
                quantity: *qty,
            })
        })
        .collect();
    bestsellers.sort_by(|a, b| b.quantity.cmp(&a.quantity).then_with(|| a.name.cmp(&b.name)));
    let sold = bestsellers.iter().map(|b| b.quantity).sum();
    bestsellers.truncate(6);
    let mut bundle_count = 0;
    for bundle in &bundles {
        if matches(bundle.created_at.in_tz("Asia/Jakarta")?.date(), year, month) {
            bundle_count += 1;
        }
    }
    let mut promo_count = 0;
    for promo in &promotions {
        if matches(promo.created_at.in_tz("Asia/Jakarta")?.date(), year, month) {
            promo_count += 1;
        }
    }
    let mut latest_run = None;
    for run in &runs {
        if matches(run.created_at.in_tz("Asia/Jakarta")?.date(), year, month) {
            latest_run = Some(run);
            break;
        }
    }
    let mut recommendation_count = 0;
    if let Some(run) = latest_run {
        let results = SawResult::query()
            .filter(SawResult::saw_run_id.eq(run.id))
            .get()
            .await?;
        for result in results
            .iter()
            .filter(|r| matches!(r.status.as_str(), "Direkomendasikan" | "Sangat Direkomendasikan"))
        {
            if Recommendation::query()
                .filter(Recommendation::saw_result_id.eq(result.id) & Recommendation::applied_at.is_null())
                .exists()
                .await?
            {
                recommendation_count += 1;
            }
        }
    }
    Ok(Dashboard {
        years: years.into_iter().rev().collect(),
        menu_count: filtered_menus.len(),
        average_margin,
        below_target,
        recommendations: recommendation_count,
        revenue: revenue.map(|v| v.round(2)),
        profit,
        sold,
        bundles: bundle_count,
        promotions: promo_count,
        bestsellers,
        reviews,
        sales: sale_rows,
    })
}
