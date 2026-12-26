use crate::models::SkillCategory as CategoryModel;
use laravel::model::update;

use super::category_store::CategoryInput;

pub async fn execute(mut category: CategoryModel, input: CategoryInput) -> laravel::Result<()> {
    update!(category {
        name: input.name,
        display_order: input.display_order,
    })
    .await
    .map(|_| ())
}
