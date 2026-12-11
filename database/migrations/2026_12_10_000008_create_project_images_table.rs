use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("project_images", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("project_id").constrained().cascade_on_delete();
            table.string("image_url");
            table.string("caption").nullable();
            table.boolean("is_cover").default(false);
            table.integer("display_order").default(0);
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
