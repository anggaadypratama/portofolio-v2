use crate::models::ProjectLink as ProjectLinkModel;
use laravel::model::create;
use laravel::str::Uuid;

pub struct ProjectLinkInput {
    pub label: String,
    pub url: String,
}

pub async fn execute(project_id: Uuid, input: ProjectLinkInput) -> laravel::Result<()> {
    create!(ProjectLinkModel {
        project_id,
        label: input.label,
        url: input.url,
    })
    .await?;

    Ok(())
}
