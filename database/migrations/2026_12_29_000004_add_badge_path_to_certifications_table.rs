use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("certifications", |table| {
            table.string("badge_path").nullable();
        })
        .await
}
