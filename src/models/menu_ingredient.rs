use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct MenuIngredient {
    pub id: u64,
    pub menu_id: u64,
    pub ingredient_id: u64,
    pub quantity: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
