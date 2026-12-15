use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
#[model]
pub struct Promotion {
    pub id: u64,
    pub menu_id: u64,
    pub name: String,
    pub discount_type: String,
    pub discount: Decimal,
    pub target_margin: Decimal,
    pub normal_price: Decimal,
    pub cost_snapshot: Decimal,
    pub discount_amount: Decimal,
    pub promo_price: Decimal,
    pub profit: Decimal,
    pub margin: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
