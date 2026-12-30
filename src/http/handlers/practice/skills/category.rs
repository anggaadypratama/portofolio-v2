use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::Valid;

use crate::actions::practice::{category_delete, category_find, category_index, category_store, category_update};
use crate::models::SkillCategory as CategoryModel;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCategoryInput {
    #[validate(required, max_length(255), unique(CategoryModel::name))]
    name: String,
    #[serde(default)]
    #[validate(min_value(0))]
    display_order: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCategoryInput {
    #[validate(required, max_length(255), unique(CategoryModel::name, ignore = route("skill_category")))]
    name: String,
    #[serde(default)]
    #[validate(min_value(0))]
    display_order: i32,
}

#[laravel::query]
pub struct CategoryFilters {
    pub category_id: Option<Uuid>,
}

pub async fn index(Query(filters): Query<CategoryFilters>) -> laravel::Result<Page> {
    let categories = category_index::execute().await?;
    let category_id = filters.category_id;

    Ok(inertia::render(
        "admin/skills/categories/Index",
        props! {
            categories,
            category => inertia::optional(async move || {
                let Some(id) = category_id else {
                    return Ok(Option::<CategoryModel>::None);
                };

                category_find::execute(id).await.map(Some)
            }),
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreCategoryInput>) -> laravel::Result<Redirect> {
    category_store::execute(category_store::CategoryInput {
        name: form.name,
        display_order: form.display_order,
    })
    .await?;

    inertia::flash("toast", "Kategori keterampilan ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::practice::skills::category::index))
}

pub async fn update(
    skill_category: CategoryModel,
    Valid(form): Valid<UpdateCategoryInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(skill_category.deleted_at.is_some(), 404)?;

    category_update::execute(
        skill_category,
        category_store::CategoryInput {
            name: form.name,
            display_order: form.display_order,
        },
    )
    .await?;

    inertia::flash("toast", "Kategori keterampilan diperbarui.")?;

    Ok(redirect!(crate::http::handlers::practice::skills::category::index))
}

pub async fn destroy(skill_category: CategoryModel) -> laravel::Result<Redirect> {
    laravel::abort_if(skill_category.deleted_at.is_some(), 404)?;

    category_delete::execute(skill_category).await?;

    inertia::flash("toast", "Kategori beserta tools-nya dihapus.")?;

    Ok(redirect!(crate::http::handlers::practice::skills::category::index))
}
