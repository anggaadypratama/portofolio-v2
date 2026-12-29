use crate::models::SkillCategory as CategoryModel;

pub async fn execute() -> laravel::Result<Vec<CategoryModel>> {
    CategoryModel::query()
        .filter(CategoryModel::deleted_at.is_null())
        .order_by(CategoryModel::display_order.asc())
        .order_by(CategoryModel::created_at.asc())
        .get()
        .await
}
