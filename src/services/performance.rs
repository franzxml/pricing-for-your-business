use crate::models::{Category, Menu, Sale};
use crate::services::pricing;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Serialize)]
pub struct PerformanceRow {
    pub name: String,
    pub category: String,
    pub quantity: u64,
    pub selling_price: Decimal,
    pub cost: Option<Decimal>,
    pub actual_margin: Option<Decimal>,
    pub target_margin: Decimal,
    pub status: String,
    pub status_key: String,
}

pub fn classify(quantity: u64, max: u64, average: f64) -> (&'static str, &'static str) {
    if quantity == 0 || max == 0 {
        return ("unrated", "Belum Dinilai");
    }
    let high = ((max as f64 * 0.65).max(average * 1.20)).ceil().max(1.0) as u64;
    let medium = ((max as f64 * 0.30).max(average * 0.55)).ceil().max(1.0) as u64;
    if quantity >= high {
        ("high", "Tinggi")
    } else if quantity >= medium {
        ("medium", "Sedang")
    } else {
        ("low", "Lemah")
    }
}

pub async fn rows(start: Date, end: Date) -> laravel::Result<Vec<PerformanceRow>> {
    let sales = Sale::query()
        .filter(Sale::sold_on.ge(start) & Sale::sold_on.le(end))
        .get()
        .await?;
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let categories = Category::query().get().await?;
    let mut totals: HashMap<u64, u64> = HashMap::new();
    for sale in sales {
        *totals.entry(sale.menu_id).or_default() += u64::from(sale.quantity);
    }
    let sold: Vec<u64> = menus
        .iter()
        .filter_map(|menu| totals.get(&menu.id).copied().filter(|qty| *qty > 0))
        .collect();
    let max = sold.iter().copied().max().unwrap_or(0);
    let average = if sold.is_empty() {
        0.0
    } else {
        sold.iter().sum::<u64>() as f64 / sold.len() as f64
    };
    let mut rows = Vec::new();
    for menu in menus {
        let quantity = totals.get(&menu.id).copied().unwrap_or(0);
        let (status_key, status) = classify(quantity, max, average);
        let (_, cost) = pricing::details(&menu).await?;
        let actual_margin = pricing::actual_margin(cost.as_ref(), &menu.selling_price);
        let category = categories
            .iter()
            .find(|c| c.id == menu.category_id)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        rows.push(PerformanceRow {
            name: menu.name,
            category,
            quantity,
            selling_price: menu.selling_price,
            cost,
            actual_margin,
            target_margin: menu.target_margin,
            status: status.into(),
            status_key: status_key.into(),
        });
    }
    rows.sort_by(|a, b| b.quantity.cmp(&a.quantity).then_with(|| a.name.cmp(&b.name)));
    Ok(rows)
}
