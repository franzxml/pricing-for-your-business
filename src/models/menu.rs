use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct Menu {
    pub id: u64,
    pub category_id: u64,
    pub name: String,
    pub selling_price: Decimal,
    pub target_margin: Decimal,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
