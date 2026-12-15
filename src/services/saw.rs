use crate::models::{Category, Criterion, MarketPrice, Menu, Sale};
use crate::services::pricing;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Detail {
    pub criterion_id: u64,
    pub name: String,
    pub kind: String,
    pub weight: i32,
    pub raw: f64,
    pub normalized: f64,
    pub weighted: f64,
}
#[derive(Clone, Serialize)]
pub struct Ranking {
    pub menu_id: u64,
    pub name: String,
    pub cost: f64,
    pub price: f64,
    pub market: f64,
    pub margin: f64,
    pub sales: f64,
    pub score: f64,
    pub status: String,
    pub rank: i32,
    pub details: Vec<Detail>,
}
#[derive(Clone)]
struct MatrixRow {
    menu: Menu,
    cost: f64,
    price: f64,
    market: f64,
    margin: f64,
    sales: f64,
}

fn num(value: &Decimal) -> f64 {
    value.to_string().parse().expect("finite decimal")
}
fn round(value: f64, digits: i32) -> f64 {
    let factor = 10f64.powi(digits);
    (value * factor).round() / factor
}
fn metric(row: &MatrixRow, criterion: &str) -> f64 {
    match criterion {
        "HPP" => row.cost,
        "Harga Pasar" => row.market,
        "Margin" => row.margin.max(0.01),
        "Penjualan" => row.sales,
        "Harga Jual" => row.price,
        _ => 0.0,
    }
}
fn status(score: f64) -> &'static str {
    if score >= 0.80 {
        "Sangat Direkomendasikan"
    } else if score >= 0.65 {
        "Direkomendasikan"
    } else if score >= 0.50 {
        "Cukup Dipertimbangkan"
    } else {
        "Perlu Pertimbangan"
    }
}

pub async fn prepare(start: Date, end: Date) -> laravel::Result<Result<Vec<Ranking>, String>> {
    let criteria = Criterion::query().order_by(Criterion::id).get().await?;
    if criteria.is_empty() {
        return Ok(Err("Data kriteria dan bobot belum tersedia.".into()));
    }
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .order_by(Menu::id)
        .get()
        .await?;
    let categories = Category::query().get().await?;
    let sales = Sale::query()
        .filter(Sale::sold_on.ge(start) & Sale::sold_on.le(end))
        .get()
        .await?;
    let has_any_sales = Sale::query().exists().await?;
    let mut matrix = Vec::new();
    let mut has_market = false;
    for menu in menus {
        let excluded = categories
            .iter()
            .find(|c| c.id == menu.category_id)
            .is_some_and(|c| c.name.trim().eq_ignore_ascii_case("Ekstra Saos dan Kecap"));
        if excluded {
            continue;
        }
        let (_, cost) = pricing::details(&menu).await?;
        let Some(cost) = cost else { continue };
        if cost <= Decimal::from(0) || menu.selling_price <= Decimal::from(0) {
            continue;
        }
        let observed = MarketPrice::query()
            .filter(MarketPrice::menu_id.eq(menu.id))
            .get()
            .await?;
        let market = if observed.is_empty() {
            0.0
        } else {
            has_market = true;
            round(
                observed.iter().map(|p| num(&p.price)).sum::<f64>() / observed.len() as f64,
                2,
            )
        };
        let margin = pricing::actual_margin(Some(&cost), &menu.selling_price)
            .map(|m| num(&m))
            .unwrap_or(0.0);
        let sales_qty = sales
            .iter()
            .filter(|s| s.menu_id == menu.id)
            .map(|s| u64::from(s.quantity))
            .sum::<u64>() as f64;
        matrix.push(MatrixRow {
            price: num(&menu.selling_price),
            menu,
            cost: num(&cost),
            market,
            margin,
            sales: sales_qty,
        });
    }
    if matrix.len() < 2 {
        return Ok(Err(
            "Minimal dua menu aktif dengan HPP dan harga jual lengkap diperlukan.".into(),
        ));
    }
    let active: Vec<_> = criteria
        .into_iter()
        .filter(|c| c.name != "Harga Pasar" || has_market)
        .collect();
    if active.is_empty() {
        return Ok(Err("Tidak ada kriteria aktif.".into()));
    }
    if active.iter().any(|c| c.name == "Penjualan") && !has_any_sales {
        return Ok(Err("Data laporan penjualan belum tersedia.".into()));
    }
    let total_weight: i32 = active.iter().map(|c| c.weight).sum();
    if total_weight <= 0 {
        return Ok(Err("Bobot kriteria tidak valid.".into()));
    }
    let mut results = Vec::new();
    for row in &matrix {
        let mut details = Vec::new();
        let mut score = 0.0;
        for c in &active {
            let raw = metric(row, &c.name);
            let values: Vec<f64> = matrix.iter().map(|m| metric(m, &c.name).max(0.0)).collect();
            let min = values.iter().copied().fold(f64::INFINITY, f64::min);
            let max = values.iter().copied().fold(0.0, f64::max);
            let value = raw.max(0.0);
            let normalized = if c.kind == "cost" {
                if max <= 0.0 {
                    0.0
                } else if min <= 0.0 {
                    if value <= 0.0 { 1.0 } else { 0.0 }
                } else {
                    round(min / value, 6)
                }
            } else if max > 0.0 {
                round(value / max, 6)
            } else {
                0.0
            };
            let normalized = normalized.clamp(0.0, 1.0);
            let weighted = round(normalized * f64::from(c.weight) / f64::from(total_weight), 6);
            score += weighted;
            details.push(Detail {
                criterion_id: c.id,
                name: c.name.clone(),
                kind: c.kind.clone(),
                weight: c.weight,
                raw: round(raw, 2),
                normalized,
                weighted,
            });
        }
        let score = round(score, 6);
        results.push(Ranking {
            menu_id: row.menu.id,
            name: row.menu.name.clone(),
            cost: row.cost,
            price: row.price,
            market: row.market,
            margin: row.margin,
            sales: row.sales,
            score,
            status: status(score).into(),
            rank: 0,
            details,
        });
    }
    results.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.cost.total_cmp(&b.cost))
            .then_with(|| b.margin.total_cmp(&a.margin))
            .then_with(|| a.name.cmp(&b.name))
    });
    for (i, result) in results.iter_mut().enumerate() {
        result.rank = (i + 1) as i32;
    }
    Ok(Ok(results))
}
