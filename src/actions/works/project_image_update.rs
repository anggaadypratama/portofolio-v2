use crate::models::ProjectImage as ProjectImageModel;
use laravel::model::update;

use super::project_image_store::{ProjectImageInput, clear_covers};

pub async fn execute(mut project_image: ProjectImageModel, input: ProjectImageInput) -> laravel::Result<()> {
    if input.is_cover {
        clear_covers(project_image.project_id, Some(project_image.id)).await?;
    }

    update!(project_image {
        image_url: input.image_url,
        caption: input.caption,
        is_cover: input.is_cover,
        display_order: input.display_order,
    })
    .await
    .map(|_| ())
}
