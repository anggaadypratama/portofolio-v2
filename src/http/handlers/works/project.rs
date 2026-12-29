use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::practice::tool_active;
use crate::actions::works::{
    experience_active, project_delete, project_find, project_index, project_store, project_update,
};
use crate::models::{Experience, Project as ProjectModel, Tool};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProjectInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(255), unique(ProjectModel::slug))]
    slug: String,
    #[validate(required, max_length(255))]
    overview: String,
    #[validate(required)]
    description: String,
    #[validate(required)]
    start_date: Date,
    #[validate(after_or_equal(start_date))]
    end_date: Option<Date>,
    #[serde(default)]
    is_featured: bool,
    #[validate(exists(Experience::id, filter = Experience::deleted_at.is_null()))]
    experience_id: Option<Uuid>,
    #[serde(default)]
    #[validate(max_items(100), each(exists(Tool::id, filter = Tool::deleted_at.is_null())))]
    tool_ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProjectInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(255), unique(ProjectModel::slug, ignore = route("project")))]
    slug: String,
    #[validate(required, max_length(255))]
    overview: String,
    #[validate(required)]
    description: String,
    #[validate(required)]
    start_date: Date,
    #[validate(after_or_equal(start_date))]
    end_date: Option<Date>,
    #[serde(default)]
    is_featured: bool,
    #[validate(exists(Experience::id, filter = Experience::deleted_at.is_null()))]
    experience_id: Option<Uuid>,
    #[serde(default)]
    #[validate(max_items(100), each(exists(Tool::id, filter = Tool::deleted_at.is_null())))]
    tool_ids: Vec<Uuid>,
}

pub async fn index() -> laravel::Result<Page> {
    let projects = project_index::execute().await?;

    Ok(inertia::render("admin/projects/Index", props! { projects }))
}

pub async fn create() -> laravel::Result<Page> {
    let tools = tool_active::execute().await?;
    let experiences = experience_active::execute().await?;

    Ok(inertia::render(
        "admin/projects/Form",
        props! {
            project => Option::<ProjectModel>::None,
            tools,
            experiences,
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreProjectInput>) -> laravel::Result<Redirect> {
    let project = project_store::execute(project_store::ProjectInput {
        title: form.title,
        slug: form.slug,
        overview: form.overview,
        description: form.description,
        start_date: form.start_date,
        end_date: form.end_date,
        is_featured: form.is_featured,
        experience_id: form.experience_id,
        tool_ids: form.tool_ids,
    })
    .await?;

    inertia::flash("toast", "Proyek berhasil ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}

pub async fn edit(project: ProjectModel) -> laravel::Result<Page> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    let project = project_find::execute(project.id).await?;
    let tools = tool_active::execute().await?;
    let experiences = experience_active::execute().await?;

    Ok(inertia::render(
        "admin/projects/Form",
        props! {
            project,
            tools,
            experiences,
        },
    ))
}

pub async fn update(project: ProjectModel, Valid(form): Valid<UpdateProjectInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    let project = project_update::execute(
        project,
        project_store::ProjectInput {
            title: form.title,
            slug: form.slug,
            overview: form.overview,
            description: form.description,
            start_date: form.start_date,
            end_date: form.end_date,
            is_featured: form.is_featured,
            experience_id: form.experience_id,
            tool_ids: form.tool_ids,
        },
    )
    .await?;

    inertia::flash("toast", "Proyek berhasil diperbarui.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}

pub async fn destroy(project: ProjectModel) -> laravel::Result<Redirect> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    project_delete::execute(project).await?;

    inertia::flash("toast", "Proyek dihapus.")?;

    Ok(redirect!(crate::http::handlers::works::project::index))
}
