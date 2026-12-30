use laravel::str::Uuid;

use crate::models::SkillCategory as CategoryModel;

pub async fn execute(id: Uuid) -> laravel::Result<CategoryModel> {
    CategoryModel::query()
        .filter(CategoryModel::id.eq(id))
        .filter(CategoryModel::deleted_at.is_null())
        .first_or_fail()
        .await
}
