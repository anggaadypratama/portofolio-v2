use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("educations", |table| {
            table.uuid("id").primary();
            table.string("institution_name");
            table.string("degree");
            table.string("field_of_study");
            table.date("start_date");
            table.date("end_date").nullable();
            table.string("gpa").nullable();
            table.text("description").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
