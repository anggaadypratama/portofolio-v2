use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("project_images", |table| {
            table.string("image_path").nullable();
        })
        .await
}
