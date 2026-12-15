use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("menus", |table| {
        table.id();
        table.foreign_id("category_id").constrained();
        table.string("name").length(100);
        table.decimal("selling_price", 12, 2);
        table.decimal("target_margin", 5, 2);
        table.soft_deletes();
        table.timestamps();
    }).await
}
