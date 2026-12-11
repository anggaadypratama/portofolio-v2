use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tools", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("category_id")
                .references("skill_categories")
                .cascade_on_delete();
            table.string("name").unique();
            table.string("icon_url");
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
