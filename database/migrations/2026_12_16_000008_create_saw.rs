use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("saw_runs", |table| {
        table.id();
        table.foreign_id("user_id").constrained();
        table.date("start_date");
        table.date("end_date");
        table.string("fingerprint").length(64);
        table.timestamps();
    }).await?;
    tx.schema().create("saw_results", |table| {
        table.id();
        table.foreign_id("saw_run_id").constrained();
        table.foreign_id("menu_id").constrained();
        table.integer("rank");
        table.decimal("score", 10, 6);
        table.string("status").length(50);
        table.decimal("cost_snapshot", 12, 2);
        table.decimal("market_snapshot", 12, 2);
        table.decimal("price_snapshot", 12, 2);
        table.timestamps();
    }).await?;
    tx.schema().create("saw_details", |table| {
        table.id();
        table.foreign_id("saw_result_id").constrained();
        table.foreign_id("criterion_id").references("criteria");
        table.string("criterion_name").length(100);
        table.string("kind").length(20);
        table.integer("weight");
        table.decimal("raw_value", 18, 2);
        table.decimal("normalized", 12, 6);
        table.decimal("weighted", 12, 6);
        table.timestamps();
    }).await
}
