use laravel::model::update;

use crate::models::{SkillCategory as CategoryModel, Tool as ToolModel};

use super::tool_delete;

pub async fn execute(mut category: CategoryModel) -> laravel::Result<()> {
    let tools = ToolModel::query()
        .filter(ToolModel::category_id.eq(category.id))
        .filter(ToolModel::deleted_at.is_null())
        .get()
        .await?;

    for tool in tools {
        tool_delete::execute(tool).await?;
    }

    update!(category {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(())
}
