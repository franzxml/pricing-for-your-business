use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("market_prices", |table| {
        table.id();
        table.foreign_id("menu_id").constrained();
        table.string("competitor").length(150);
        table.decimal("price", 12, 2);
        table.date("observed_on");
        table.timestamps();
    }).await
}
