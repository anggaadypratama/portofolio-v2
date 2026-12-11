use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("profiles", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").unique().constrained().cascade_on_delete();
            table.string("headline");
            table.text("about");
            table.string("location");
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
