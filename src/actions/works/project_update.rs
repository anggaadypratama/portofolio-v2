use crate::models::Project as ProjectModel;
use laravel::model::update;

use super::project_store::ProjectInput;

pub async fn execute(mut project: ProjectModel, input: ProjectInput) -> laravel::Result<ProjectModel> {
    update!(project {
        title: input.title,
        slug: input.slug,
        overview: input.overview,
        description: input.description,
        start_date: input.start_date,
        end_date: input.end_date,
        is_featured: input.is_featured,
        experience_id: input.experience_id,
    })
    .await?;

    project.tools().sync(&input.tool_ids).await?;

    Ok(project)
}
