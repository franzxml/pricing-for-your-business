use crate::models::Menu;
use crate::services::pricing;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

#[derive(Serialize)]
struct Summary {
    id: u64,
    name: String,
    selling_price: Decimal,
    target_margin: Decimal,
    cost: Option<Decimal>,
    actual_margin: Option<Decimal>,
    recommended_price: Option<Decimal>,
}

pub async fn index() -> laravel::Result<View> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let mut summaries = Vec::new();
    for menu in menus {
        let (_, cost) = pricing::details(&menu).await?;
        let actual_margin = pricing::actual_margin(cost.as_ref(), &menu.selling_price);
        let recommended_price = pricing::recommended_price(cost.as_ref(), &menu.target_margin);
        summaries.push(Summary {
            id: menu.id,
            name: menu.name,
            selling_price: menu.selling_price,
            target_margin: menu.target_margin,
            cost,
            actual_margin,
            recommended_price,
        });
    }
    Ok(view("pricing", data! { summaries }))
}
