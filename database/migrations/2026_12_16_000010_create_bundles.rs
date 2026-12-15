use laravel::db::Transaction;
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("bundles", |table| {
        table.id(); table.string("name").length(120); table.decimal("price", 12, 2); table.decimal("target_margin", 5, 2).nullable(); table.string("status").length(16); table.timestamps();
    }).await?;
    tx.schema().create("bundle_items", |table| {
        table.id(); table.foreign_id("bundle_id").constrained().cascade_on_delete(); table.foreign_id("menu_id").constrained(); table.integer("quantity"); table.unique(["bundle_id", "menu_id"]); table.timestamps();
    }).await
}
