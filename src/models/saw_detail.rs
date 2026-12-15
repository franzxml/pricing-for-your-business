use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
#[model]
pub struct SawDetail {
    pub id: u64,
    pub saw_result_id: u64,
    pub criterion_id: u64,
    pub criterion_name: String,
    pub kind: String,
    pub weight: i32,
    pub raw_value: Decimal,
    pub normalized: Decimal,
    pub weighted: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
