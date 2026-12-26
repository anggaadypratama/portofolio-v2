use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions::works::{project_link_delete, project_link_store};
use crate::models::{Project as ProjectModel, ProjectLink as ProjectLinkModel};

#[laravel::input]
#[validate(authenticated, form = "link")]
pub struct ProjectLinkInput {
    #[validate(required, max_length(255))]
    label: String,
    #[validate(required, url, max_length(255))]
    url: String,
}

pub async fn store(project: ProjectModel, Valid(form): Valid<ProjectLinkInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    project_link_store::execute(
        project.id,
        project_link_store::ProjectLinkInput {
            label: form.label,
            url: form.url,
        },
    )
    .await?;

    inertia::flash("toast", "Tautan proyek ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}

pub async fn destroy(project: ProjectModel, project_link: ProjectLinkModel) -> laravel::Result<Redirect> {
    laravel::abort_if(
        project_link.project_id != project.id || project_link.deleted_at.is_some(),
        404,
    )?;

    project_link_delete::execute(project_link).await?;

    inertia::flash("toast", "Tautan proyek dihapus.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}
