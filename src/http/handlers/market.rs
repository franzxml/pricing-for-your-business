use crate::models::{MarketPrice, Menu};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

#[derive(Serialize)]
struct MarketSummary {
    name: String,
    count: usize,
    average: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MarketInput {
    #[validate(required, exists(Menu::id))]
    menu_id: u64,
    #[validate(required, max_length(150))]
    competitor: String,
    #[validate(required, min_value(0), max_value(9999999999.99))]
    price: Decimal,
    #[validate(required)]
    observed_on: Date,
}
#[laravel::query]
pub struct MarketFilters {
    menu_id: Option<u64>,
    per_page: Option<u64>,
}

pub async fn index(Query(filters): Query<MarketFilters>) -> laravel::Result<View> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(10);
    let active_ids: Vec<u64> = menus.iter().map(|menu| menu.id).collect();
    let mut query = MarketPrice::query().filter(MarketPrice::menu_id.is_in(active_ids));
    if let Some(id) = filters.menu_id {
        query = query.filter(MarketPrice::menu_id.eq(id));
    }
    let prices = query
        .order_by(MarketPrice::observed_on.desc())
        .order_by(MarketPrice::id.desc())
        .paginate(per_page)
        .await?
        .with_query_string();
    let selected_menu = filters.menu_id;
    let mut summaries = Vec::new();
    for menu in &menus {
        if selected_menu.is_some() && selected_menu != Some(menu.id) {
            continue;
        }
        let rows = MarketPrice::query()
            .filter(MarketPrice::menu_id.eq(menu.id))
            .get()
            .await?;
        if rows.is_empty() {
            continue;
        }
        let mut sum = Decimal::from(0);
        for row in &rows {
            sum = &sum + &row.price;
        }
        let average = (sum / Decimal::from(rows.len() as i64)).round(2);
        summaries.push(MarketSummary {
            name: menu.name.clone(),
            count: rows.len(),
            average,
        });
    }
    Ok(view(
        "market",
        data! { menus, prices, selected_menu, per_page, summaries },
    ))
}

pub async fn store(form: Valid<MarketInput>) -> laravel::Result<Redirect> {
    if form.price <= Decimal::from(0) {
        invalid!(price => "Harga harus lebih besar dari nol.");
    }
    create!(MarketPrice {
        menu_id: form.menu_id,
        competitor: &form.competitor,
        price: &form.price,
        observed_on: form.observed_on
    })
    .await?;
    Ok(Redirect::to("/market"))
}

pub async fn edit(market_price: MarketPrice) -> laravel::Result<View> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    Ok(view("market-edit", data! { market_price, menus }))
}

pub async fn update(mut market_price: MarketPrice, form: Valid<MarketInput>) -> laravel::Result<Redirect> {
    if form.price <= Decimal::from(0) {
        invalid!(price => "Harga harus lebih besar dari nol.");
    }
    update!(market_price {
        menu_id: form.menu_id,
        competitor: &form.competitor,
        price: &form.price,
        observed_on: form.observed_on
    })
    .await?;
    Ok(Redirect::to("/market"))
}

pub async fn destroy(market_price: MarketPrice) -> laravel::Result<Redirect> {
    market_price.delete().await?;
    Ok(Redirect::to("/market"))
}
