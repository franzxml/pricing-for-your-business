use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("price_histories", |table| {
        table.id();
        table.foreign_id("menu_id").constrained();
        table.foreign_id("user_id").constrained();
        table.decimal("old_price", 12, 2);
        table.decimal("new_price", 12, 2);
        table.string("source").length(32);
        table.timestamp("changed_at");
        table.timestamps();
    }).await
}
