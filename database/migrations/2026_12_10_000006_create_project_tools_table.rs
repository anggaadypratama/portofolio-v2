use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("project_tools", |table| {
            table.foreign_uuid("project_id").constrained().cascade_on_delete();
            table.foreign_uuid("tool_id").constrained().cascade_on_delete();
            table.primary(["project_id", "tool_id"]);
        })
        .await
}
