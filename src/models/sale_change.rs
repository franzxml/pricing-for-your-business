use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SaleChange {
    pub id: u64,
    pub sale_id: u64,
    pub user_id: u64,
    pub old_quantity: u32,
    pub new_quantity: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
