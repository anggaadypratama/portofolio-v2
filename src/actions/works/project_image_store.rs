use crate::models::ProjectImage as ProjectImageModel;
use laravel::model::{create, update};
use laravel::str::Uuid;

pub struct ProjectImageInput {
    pub image_url: String,
    pub caption: Option<String>,
    pub is_cover: bool,
    pub display_order: i32,
}

pub async fn execute(project_id: Uuid, input: ProjectImageInput) -> laravel::Result<()> {
    if input.is_cover {
        clear_covers(project_id, None).await?;
    }

    create!(ProjectImageModel {
        project_id,
        image_url: input.image_url,
        caption: input.caption,
        is_cover: input.is_cover,
        display_order: input.display_order,
    })
    .await?;

    Ok(())
}

pub async fn clear_covers(project_id: Uuid, except: Option<Uuid>) -> laravel::Result<()> {
    let mut query = ProjectImageModel::query()
        .filter(ProjectImageModel::project_id.eq(project_id))
        .filter(ProjectImageModel::is_cover.eq(true))
        .filter(ProjectImageModel::deleted_at.is_null());

    if let Some(except) = except {
        query = query.filter(!ProjectImageModel::id.eq(except));
    }

    let covers = query.get().await?;
    for mut cover in covers {
        update!(cover { is_cover: false }).await?;
    }

    Ok(())
}
