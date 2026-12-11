use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("certifications", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("issuing_organization");
            table.date("issue_date");
            table.date("expiration_date").nullable();
            table.string("credential_id").nullable();
            table.string("credential_url").nullable();
            table.string("badge_url").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
