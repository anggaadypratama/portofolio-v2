use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("skill_categories", |table| {
            table.uuid("id").primary();
            table.string("name").unique();
            table.integer("display_order").default(0);
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
