use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
#[model]
pub struct SawResult {
    pub id: u64,
    pub saw_run_id: u64,
    pub menu_id: u64,
    pub rank: i32,
    pub score: Decimal,
    pub status: String,
    pub cost_snapshot: Decimal,
    pub market_snapshot: Decimal,
    pub price_snapshot: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
