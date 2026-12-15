use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "criteria")]
pub struct Criterion {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub weight: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
