use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::works::{project_delete, project_store, project_update};
use crate::models::{
    Experience, Project as ProjectModel, ProjectImage as ProjectImageModel, ProjectLink as ProjectLinkModel, Tool,
};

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
    let projects = ProjectModel::query()
        .filter(ProjectModel::deleted_at.is_null())
        .order_by(ProjectModel::is_featured.desc())
        .order_by(ProjectModel::start_date.desc())
        .get()
        .await?;

    Ok(inertia::render("admin/projects/Index", props! { projects }))
}

pub async fn create() -> laravel::Result<Page> {
    let tools = active_tools().await?;
    let experiences = active_experiences().await?;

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

    let project = ProjectModel::query()
        .filter(ProjectModel::id.eq(project.id))
        .with((
            ProjectModel::tools.query(|tools| tools.filter(Tool::deleted_at.is_null()).order_by(Tool::name.asc())),
            ProjectModel::links.query(|links| {
                links
                    .filter(ProjectLinkModel::deleted_at.is_null())
                    .order_by(ProjectLinkModel::created_at.asc())
            }),
            ProjectModel::images.query(|images| {
                images
                    .filter(ProjectImageModel::deleted_at.is_null())
                    .order_by(ProjectImageModel::display_order.asc())
                    .order_by(ProjectImageModel::created_at.asc())
            }),
        ))
        .first_or_fail()
        .await?;

    let tools = active_tools().await?;
    let experiences = active_experiences().await?;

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

async fn active_tools() -> laravel::Result<Vec<Tool>> {
    Tool::query()
        .filter(Tool::deleted_at.is_null())
        .order_by(Tool::name.asc())
        .get()
        .await
}

async fn active_experiences() -> laravel::Result<Vec<Experience>> {
    Experience::query()
        .filter(Experience::deleted_at.is_null())
        .order_by(Experience::start_date.desc())
        .get()
        .await
}
