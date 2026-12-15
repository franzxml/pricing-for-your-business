use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
#[model]
pub struct Recommendation {
    pub id: u64,
    pub saw_result_id: u64,
    pub price: Decimal,
    pub applied_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
