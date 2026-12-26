use crate::models::Tool as ToolModel;
use laravel::model::update;

use super::tool_store::ToolInput;

pub async fn execute(mut tool: ToolModel, input: ToolInput) -> laravel::Result<()> {
    update!(tool {
        category_id: input.category_id,
        name: input.name,
        icon_url: input.icon_url,
    })
    .await
    .map(|_| ())
}
