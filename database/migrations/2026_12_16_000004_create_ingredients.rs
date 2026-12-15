use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("ingredients", |table| {
        table.id();
        table.string("name").length(100);
        table.string("kind").length(50);
        table.string("unit").length(30);
        table.decimal("unit_price", 12, 2);
        table.string("supplier").length(150).nullable();
        table.timestamps();
    }).await?;
    tx.schema().create("menu_ingredients", |table| {
        table.id();
        table.foreign_id("menu_id").constrained();
        table.foreign_id("ingredient_id").constrained();
        table.decimal("quantity", 12, 3);
        table.unique(["menu_id", "ingredient_id"]);
        table.timestamps();
    }).await
}
