use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("experiences", |table| {
            table.uuid("id").primary();
            table.string("company_name");
            table.string("role_title");
            table.string("employment_type");
            table.date("start_date");
            table.date("end_date").nullable();
            table.text("description");
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
