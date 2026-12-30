use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::Valid;

use crate::actions::practice::{category_index, tool_delete, tool_find, tool_index, tool_store, tool_update};
use crate::models::{SkillCategory as CategoryModel, Tool as ToolModel};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreToolInput {
    #[validate(required, exists(CategoryModel::id, filter = CategoryModel::deleted_at.is_null()))]
    category_id: Uuid,
    #[validate(required, max_length(255), unique(ToolModel::name))]
    name: String,
    #[validate(required, image, max_kilobytes(2048))]
    icon: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateToolInput {
    #[validate(required, exists(CategoryModel::id, filter = CategoryModel::deleted_at.is_null()))]
    category_id: Uuid,
    #[validate(required, max_length(255), unique(ToolModel::name, ignore = route("tool")))]
    name: String,
    #[validate(image, max_kilobytes(2048))]
    icon: Option<UploadedFile>,
}

#[laravel::query]
pub struct ToolFilters {
    pub tool_id: Option<Uuid>,
}

pub async fn index(Query(filters): Query<ToolFilters>) -> laravel::Result<Page> {
    let tools = tool_index::execute().await?;
    let categories = category_index::execute().await?;
    let tool_id = filters.tool_id;

    Ok(inertia::render(
        "admin/skills/tools/Index",
        props! {
            tools,
            categories,
            tool => inertia::optional(async move || {
                let Some(id) = tool_id else {
                    return Ok(Option::<ToolModel>::None);
                };

                tool_find::execute(id).await.map(Some)
            }),
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreToolInput>) -> laravel::Result<Redirect> {
    tool_store::execute(tool_store::ToolInput {
        category_id: form.category_id,
        name: form.name,
        icon: form.icon,
    })
    .await?;

    inertia::flash("toast", "Tool ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::practice::skills::tool::index))
}

pub async fn update(tool: ToolModel, Valid(form): Valid<UpdateToolInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(tool.deleted_at.is_some(), 404)?;

    tool_update::execute(
        tool,
        tool_store::ToolInput {
            category_id: form.category_id,
            name: form.name,
            icon: form.icon,
        },
    )
    .await?;

    inertia::flash("toast", "Tool diperbarui.")?;

    Ok(redirect!(crate::http::handlers::practice::skills::tool::index))
}

pub async fn destroy(tool: ToolModel) -> laravel::Result<Redirect> {
    laravel::abort_if(tool.deleted_at.is_some(), 404)?;

    tool_delete::execute(tool).await?;

    inertia::flash("toast", "Tool dihapus.")?;

    Ok(redirect!(crate::http::handlers::practice::skills::tool::index))
}
