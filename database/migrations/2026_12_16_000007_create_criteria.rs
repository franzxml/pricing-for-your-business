use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("criteria", |table| {
        table.id();
        table.string("name").length(100).unique();
        table.string("kind").length(20);
        table.integer("weight");
        table.timestamps();
    }).await
}
