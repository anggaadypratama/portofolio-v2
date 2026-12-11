use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inquiries", |table| {
            table.uuid("id").primary();
            table.string("sender_name");
            table.string("sender_email");
            table.string("subject").nullable();
            table.text("message");
            table
                .enumeration("status", ["unread", "read", "replied", "archived"])
                .default("unread");
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
