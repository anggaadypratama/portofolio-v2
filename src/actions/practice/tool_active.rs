use crate::models::Tool as ToolModel;

pub async fn execute() -> laravel::Result<Vec<ToolModel>> {
    ToolModel::query()
        .filter(ToolModel::deleted_at.is_null())
        .order_by(ToolModel::name.asc())
        .get()
        .await
}
