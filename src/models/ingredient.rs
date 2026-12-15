use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct Ingredient {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub unit: String,
    pub unit_price: Decimal,
    pub supplier: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
