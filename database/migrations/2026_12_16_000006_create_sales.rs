use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("sales", |table| {
        table.id();
        table.foreign_id("menu_id").constrained();
        table.foreign_id("user_id").constrained();
        table.date("sold_on");
        table.integer("quantity");
        table.string("notes").length(255).nullable();
        table.decimal("recorded_price", 12, 2).nullable();
        table.decimal("recorded_cost", 18, 2).nullable();
        table.unique(["menu_id", "sold_on"]);
        table.timestamps();
    }).await?;
    tx.schema().create("sale_changes", |table| {
        table.id();
        table.foreign_id("sale_id").constrained().cascade_on_delete();
        table.foreign_id("user_id").constrained();
        table.integer("old_quantity");
        table.integer("new_quantity");
        table.timestamps();
    }).await
}
