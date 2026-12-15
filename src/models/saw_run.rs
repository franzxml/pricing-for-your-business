use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};
#[model]
pub struct SawRun {
    pub id: u64,
    pub user_id: u64,
    pub start_date: Date,
    pub end_date: Date,
    pub fingerprint: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
