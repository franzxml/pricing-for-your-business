use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct MarketPrice {
    pub id: u64,
    pub menu_id: u64,
    pub competitor: String,
    pub price: Decimal,
    pub observed_on: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
