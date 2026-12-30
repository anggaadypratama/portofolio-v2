use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tools", |table| {
            table.string("icon_path").nullable();
        })
        .await
}
