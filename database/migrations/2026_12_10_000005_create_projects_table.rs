use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("experience_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.string("overview");
            table.text("description");
            table.date("start_date");
            table.date("end_date").nullable();
            table.boolean("is_featured").default(false);
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
