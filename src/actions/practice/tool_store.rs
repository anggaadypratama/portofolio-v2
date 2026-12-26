use crate::models::Tool as ToolModel;
use laravel::model::create;
use laravel::str::Uuid;

pub struct ToolInput {
    pub category_id: Uuid,
    pub name: String,
    pub icon_url: String,
}

pub async fn execute(input: ToolInput) -> laravel::Result<()> {
    create!(ToolModel {
        category_id: input.category_id,
        name: input.name,
        icon_url: input.icon_url,
    })
    .await?;

    Ok(())
}
