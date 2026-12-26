use crate::models::{Project as ProjectModel, ProjectImage as ProjectImageModel, ProjectLink as ProjectLinkModel};
use laravel::model::update;

pub async fn execute(project: ProjectModel) -> laravel::Result<()> {
    let links = ProjectLinkModel::query()
        .filter(ProjectLinkModel::project_id.eq(project.id))
        .filter(ProjectLinkModel::deleted_at.is_null())
        .get()
        .await?;

    for mut link in links {
        update!(link {
            deleted_at: laravel::now()
        })
        .await?;
    }

    let images = ProjectImageModel::query()
        .filter(ProjectImageModel::project_id.eq(project.id))
        .filter(ProjectImageModel::deleted_at.is_null())
        .get()
        .await?;

    for mut image in images {
        update!(image {
            deleted_at: laravel::now()
        })
        .await?;
    }

    let tools = project.tools().get().await?;
    let tool_ids: Vec<_> = tools.into_iter().map(|tool| tool.id).collect();
    if !tool_ids.is_empty() {
        project.tools().detach(&tool_ids).await?;
    }

    let mut project = project;
    update!(project {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(())
}
