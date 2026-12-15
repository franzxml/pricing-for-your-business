use laravel::db::Transaction;
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("promotions", |table| {
        table.id(); table.foreign_id("menu_id").constrained(); table.string("name").length(120); table.string("discount_type").length(32); table.decimal("discount", 12, 2); table.decimal("target_margin", 5, 2); table.decimal("normal_price", 12, 2); table.decimal("cost_snapshot", 18, 2); table.decimal("discount_amount", 12, 2); table.decimal("promo_price", 12, 2); table.decimal("profit", 18, 2); table.decimal("margin", 10, 2); table.timestamps();
    }).await
}
