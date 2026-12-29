use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions::works::{project_image_delete, project_image_store, project_image_update};
use crate::models::{Project as ProjectModel, ProjectImage as ProjectImageModel};

#[laravel::input]
#[validate(authenticated, form = "image")]
pub struct StoreProjectImageInput {
    #[validate(required, image, max_kilobytes(2048))]
    image: Option<UploadedFile>,
    #[validate(max_length(255))]
    caption: Option<String>,
    #[serde(default)]
    is_cover: bool,
    #[serde(default)]
    #[validate(min_value(0))]
    display_order: i32,
}

#[laravel::input]
#[validate(authenticated, form = "image")]
pub struct UpdateProjectImageInput {
    #[validate(image, max_kilobytes(2048))]
    image: Option<UploadedFile>,
    #[validate(max_length(255))]
    caption: Option<String>,
    #[serde(default)]
    is_cover: bool,
    #[serde(default)]
    #[validate(min_value(0))]
    display_order: i32,
}

pub async fn store(project: ProjectModel, Valid(form): Valid<StoreProjectImageInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(project.deleted_at.is_some(), 404)?;

    project_image_store::execute(
        project.id,
        project_image_store::ProjectImageInput {
            image: form.image,
            caption: form.caption,
            is_cover: form.is_cover,
            display_order: form.display_order,
        },
    )
    .await?;

    inertia::flash("toast", "Gambar proyek ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}

pub async fn update(
    project: ProjectModel,
    project_image: ProjectImageModel,
    Valid(form): Valid<UpdateProjectImageInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(
        project_image.project_id != project.id || project_image.deleted_at.is_some(),
        404,
    )?;

    project_image_update::execute(
        project_image,
        project_image_store::ProjectImageInput {
            image: form.image,
            caption: form.caption,
            is_cover: form.is_cover,
            display_order: form.display_order,
        },
    )
    .await?;

    inertia::flash("toast", "Gambar proyek diperbarui.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}

pub async fn destroy(project: ProjectModel, project_image: ProjectImageModel) -> laravel::Result<Redirect> {
    laravel::abort_if(
        project_image.project_id != project.id || project_image.deleted_at.is_some(),
        404,
    )?;

    project_image_delete::execute(project_image).await?;

    inertia::flash("toast", "Gambar proyek dihapus.")?;

    Ok(redirect!(crate::http::handlers::works::project::edit, &project))
}
