use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions::practice::{category_delete, category_store, category_update};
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

pub async fn index() -> laravel::Result<Page> {
    let categories = CategoryModel::query()
        .filter(CategoryModel::deleted_at.is_null())
        .order_by(CategoryModel::display_order.asc())
        .order_by(CategoryModel::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render("admin/skills/categories/Index", props! { categories }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/skills/categories/Form",
        props! {
            category => Option::<CategoryModel>::None,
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

pub async fn edit(skill_category: CategoryModel) -> laravel::Result<Page> {
    laravel::abort_if(skill_category.deleted_at.is_some(), 404)?;

    Ok(inertia::render(
        "admin/skills/categories/Form",
        props! { category => skill_category },
    ))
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
