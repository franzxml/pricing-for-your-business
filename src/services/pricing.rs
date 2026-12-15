use crate::models::{Ingredient, Menu, MenuIngredient};
use laravel::numeric::Decimal;
use serde::Serialize;

#[derive(Serialize)]
pub struct CostLine {
    pub id: u64,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub cost: Decimal,
}

pub async fn details(menu: &Menu) -> laravel::Result<(Vec<CostLine>, Option<Decimal>)> {
    let items = MenuIngredient::query()
        .filter(MenuIngredient::menu_id.eq(menu.id))
        .get()
        .await?;
    let mut total = Decimal::from(0);
    let mut lines = Vec::new();
    for item in items {
        let ingredient = Ingredient::find_or_fail(item.ingredient_id).await?;
        let cost = &item.quantity * &ingredient.unit_price;
        total = &total + &cost;
        lines.push(CostLine {
            id: item.id,
            name: ingredient.name,
            unit: ingredient.unit,
            quantity: item.quantity,
            unit_price: ingredient.unit_price,
            cost: cost.round(2),
        });
    }
    let cost = if lines.is_empty() { None } else { Some(total.round(2)) };
    Ok((lines, cost))
}

pub fn actual_margin(cost: Option<&Decimal>, price: &Decimal) -> Option<Decimal> {
    let cost = cost?;
    if price <= &Decimal::from(0) {
        return None;
    }
    Some((((price - cost) / price) * Decimal::from(100)).round(2))
}

pub fn recommended_price(cost: Option<&Decimal>, target: &Decimal) -> Option<Decimal> {
    let cost = cost?;
    if target < &Decimal::from(0) || target >= &Decimal::from(100) {
        return None;
    }
    let divisor = Decimal::from(1) - (target / Decimal::from(100));
    Some((cost / divisor).round(0))
}
