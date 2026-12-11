use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("project_links", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("project_id").constrained().cascade_on_delete();
            table.string("label");
            table.string("url");
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
