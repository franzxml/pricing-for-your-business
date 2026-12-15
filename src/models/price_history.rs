use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct PriceHistory {
    pub id: u64,
    pub menu_id: u64,
    pub user_id: u64,
    pub old_price: Decimal,
    pub new_price: Decimal,
    pub source: String,
    pub changed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
