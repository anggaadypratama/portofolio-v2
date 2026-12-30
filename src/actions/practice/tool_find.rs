use laravel::str::Uuid;

use crate::models::Tool as ToolModel;

pub async fn execute(id: Uuid) -> laravel::Result<ToolModel> {
    ToolModel::query()
        .filter(ToolModel::id.eq(id))
        .filter(ToolModel::deleted_at.is_null())
        .first_or_fail()
        .await
}
