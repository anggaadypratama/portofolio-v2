use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contacts", |table| {
            table.uuid("id").primary();
            table.string("platform");
            table.string("username").nullable();
            table.string("url");
            table.string("icon_url");
            table.boolean("is_active").default(true);
            table.integer("display_order").default(0);
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
