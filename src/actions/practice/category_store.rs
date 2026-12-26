use crate::models::SkillCategory as CategoryModel;
use laravel::model::create;

pub struct CategoryInput {
    pub name: String,
    pub display_order: i32,
}

pub async fn execute(input: CategoryInput) -> laravel::Result<()> {
    create!(CategoryModel {
        name: input.name,
        display_order: input.display_order,
    })
    .await?;

    Ok(())
}
