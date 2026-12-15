use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
#[model]
pub struct Bundle {
    pub id: u64,
    pub name: String,
    pub price: Decimal,
    pub target_margin: Option<Decimal>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
