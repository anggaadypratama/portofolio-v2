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

#[laravel::query]
pub struct ProjectFilters {
    pub project_id: Option<Uuid>,
}

pub async fn index(Query(filters): Query<ProjectFilters>) -> laravel::Result<Page> {
    let projects = project_index::execute().await?;
    let tools = tool_active::execute().await?;
    let experiences = experience_active::execute().await?;
    let project_id = filters.project_id;

    Ok(inertia::render(
        "admin/projects/Index",
        props! {
            projects,
            tools,
            experiences,
            project => inertia::optional(async move || {
                let Some(id) = project_id else {
                    return Ok(Option::<ProjectModel>::None);
                };

                project_find::execute(id).await.map(Some)
            }),
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreProjectInput>) -> laravel::Result<Redirect> {
    project_store::execute(project_store::ProjectInput {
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

    Ok(redirect!(crate::http::handlers::works::project::index))
}

pub async fn update(project: ProjectModel, Valid(form): Valid<UpdateProjectInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    project_update::execute(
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

    Ok(redirect!(crate::http::handlers::works::project::index))
}

pub async fn destroy(project: ProjectModel) -> laravel::Result<Redirect> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    project_delete::execute(project).await?;

    inertia::flash("toast", "Proyek dihapus.")?;

    Ok(redirect!(crate::http::handlers::works::project::index))
}
