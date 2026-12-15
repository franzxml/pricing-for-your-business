use crate::models::{Bundle, BundleItem, Menu};
use crate::services::pricing;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Validate, invalid};
use laravel::view::View;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Validate)]
pub struct BundleItemInput {
    menu_id: u64,
    quantity: Option<i32>,
}
#[laravel::input]
#[validate(authenticated)]
pub struct BundleInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, min_value(0), max_value(9999999999.99))]
    price: Decimal,
    #[validate(one_of("aktif", "nonaktif"))]
    status: String,
    #[validate(min_value(0))]
    target_margin: Option<Decimal>,
    items: Vec<BundleItemInput>,
}
#[laravel::query]
pub struct Filters {
    q: Option<String>,
    per_page: Option<u64>,
}
#[derive(Serialize)]
struct MenuOption {
    id: u64,
    name: String,
    quantity: i32,
    cost: Option<Decimal>,
}
#[derive(Serialize)]
struct BundleRow {
    id: u64,
    name: String,
    price: Decimal,
    status: String,
    target: Option<Decimal>,
    cost: Decimal,
    margin: Option<Decimal>,
    description: String,
    below_cost: bool,
    below_target: bool,
}

async fn grouped(input: &BundleInput) -> laravel::Result<Option<BTreeMap<u64, i32>>> {
    let mut items = BTreeMap::new();
    for item in &input.items {
        let qty = item.quantity.unwrap_or(0);
        if qty < 0 || qty > 1000000 {
            return Ok(None);
        }
        if qty == 0 {
            continue;
        }
        let menu = Menu::find_or_fail(item.menu_id).await?;
        if menu.deleted_at.is_some() {
            return Ok(None);
        }
        let count = items.entry(item.menu_id).or_insert(0i32);
        let Some(sum) = count.checked_add(qty) else {
            return Ok(None);
        };
        *count = sum;
    }
    if items.values().map(|&n| i64::from(n)).sum::<i64>() < 2 {
        return Ok(None);
    }
    Ok(Some(items))
}

async fn menu_options(bundle: Option<&Bundle>) -> laravel::Result<Vec<MenuOption>> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let items = if let Some(bundle) = bundle {
        BundleItem::query()
            .filter(BundleItem::bundle_id.eq(bundle.id))
            .get()
            .await?
    } else {
        Vec::new()
    };
    let mut options = Vec::new();
    for menu in menus {
        let quantity = items
            .iter()
            .find(|i| i.menu_id == menu.id)
            .map(|i| i.quantity)
            .unwrap_or(0);
        let cost = pricing::details(&menu).await?.1;
        options.push(MenuOption {
            id: menu.id,
            name: menu.name,
            quantity,
            cost,
        });
    }
    Ok(options)
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let q = filters.q.unwrap_or_default().trim().to_string();
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(5);
    let mut query = Bundle::query();
    if !q.is_empty() {
        query = query.filter(Bundle::name.contains(&q));
    }
    let bundles = query
        .order_by(Bundle::id.desc())
        .paginate(per_page)
        .await?
        .with_query_string();
    let mut rows = Vec::new();
    for bundle in bundles.items() {
        let items = BundleItem::query()
            .filter(BundleItem::bundle_id.eq(bundle.id))
            .get()
            .await?;
        let mut cost = Decimal::from(0);
        let mut names = Vec::new();
        for item in items {
            let menu = Menu::find_or_fail(item.menu_id).await?;
            let line_cost = pricing::details(&menu).await?.1.unwrap_or_else(|| Decimal::from(0));
            cost = &cost + &(line_cost * Decimal::from(item.quantity));
            names.push(format!("{} ({}x)", menu.name, item.quantity));
        }
        let margin = if bundle.price == Decimal::from(0) && cost > Decimal::from(0) {
            Some(Decimal::from(-100))
        } else {
            pricing::actual_margin(Some(&cost), &bundle.price)
        };
        let below_cost = bundle.price > Decimal::from(0) && bundle.price < cost;
        let below_target = margin
            .as_ref()
            .zip(bundle.target_margin.as_ref())
            .is_some_and(|(m, t)| m < t);
        rows.push(BundleRow {
            id: bundle.id,
            name: bundle.name.clone(),
            price: bundle.price.clone(),
            status: bundle.status.clone(),
            target: bundle.target_margin.clone(),
            cost,
            margin,
            description: names.join(", "),
            below_cost,
            below_target,
        });
    }
    Ok(view("bundles", data! { bundles, rows, q, per_page }))
}

pub async fn create_form() -> laravel::Result<View> {
    let options = menu_options(None).await?;
    Ok(view("bundle-form", data! { options, bundle => Option::<Bundle>::None }))
}
pub async fn edit(bundle: Bundle) -> laravel::Result<View> {
    let options = menu_options(Some(&bundle)).await?;
    Ok(view("bundle-form", data! { options, bundle => Some(bundle) }))
}

async fn save(bundle: Option<Bundle>, input: &BundleInput) -> laravel::Result<Bundle> {
    if input.target_margin.as_ref().is_some_and(|m| m >= &Decimal::from(100)) {
        invalid!(target_margin => "Target margin harus kurang dari 100%.");
    }
    let Some(items) = grouped(input).await? else {
        invalid!(items => "Pilih minimal dua porsi menu aktif.");
    };
    db::transaction(async |_| {
        let bundle = if let Some(mut bundle) = bundle {
            update!(bundle {
                name: &input.name,
                price: &input.price,
                target_margin: &input.target_margin,
                status: &input.status
            })
            .await?;
            BundleItem::query()
                .filter(BundleItem::bundle_id.eq(bundle.id))
                .delete()
                .await?;
            bundle
        } else {
            create!(Bundle {
                name: &input.name,
                price: &input.price,
                target_margin: &input.target_margin,
                status: &input.status
            })
            .await?
        };
        for (menu_id, quantity) in items {
            create!(BundleItem {
                bundle_id: bundle.id,
                menu_id,
                quantity
            })
            .await?;
        }
        Ok(bundle)
    })
    .await
}

pub async fn store(form: Valid<BundleInput>) -> laravel::Result<Redirect> {
    save(None, &form).await?;
    Ok(Redirect::to("/bundles"))
}
pub async fn update(bundle: Bundle, form: Valid<BundleInput>) -> laravel::Result<Redirect> {
    save(Some(bundle), &form).await?;
    Ok(Redirect::to("/bundles"))
}
pub async fn destroy(bundle: Bundle) -> laravel::Result<Redirect> {
    bundle.delete().await?;
    Ok(Redirect::to("/bundles"))
}
