use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("recommendations", |table| {
        table.id();
        table.foreign_id("saw_result_id").unique().constrained();
        table.decimal("price", 12, 2);
        table.timestamp("applied_at").nullable();
        table.timestamps();
    }).await
}
