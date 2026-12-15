use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Sale {
    pub id: u64,
    pub menu_id: u64,
    pub user_id: u64,
    pub sold_on: Date,
    pub quantity: u32,
    pub notes: Option<String>,
    pub recorded_price: Option<Decimal>,
    pub recorded_cost: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
