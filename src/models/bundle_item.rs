use laravel::model::model;
use laravel::time::Timestamp;
#[model]
pub struct BundleItem {
    pub id: u64,
    pub bundle_id: u64,
    pub menu_id: u64,
    pub quantity: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
