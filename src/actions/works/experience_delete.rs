use crate::models::{Experience as ExperienceModel, Project as ProjectModel};
use laravel::model::update;

pub async fn execute(mut experience: ExperienceModel) -> laravel::Result<()> {
    let projects = ProjectModel::query()
        .filter(ProjectModel::experience_id.eq(experience.id))
        .filter(ProjectModel::deleted_at.is_null())
        .get()
        .await?;

    for mut project in projects {
        update!(project { experience_id: None }).await?;
    }

    update!(experience {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(())
}
