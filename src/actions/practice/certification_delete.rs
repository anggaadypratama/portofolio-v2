use crate::models::Certification as CertificationModel;
use laravel::model::update;
use laravel::storage;

pub async fn execute(mut certification: CertificationModel) -> laravel::Result<()> {
    update!(certification {
        deleted_at: laravel::now()
    })
    .await?;

    if let Some(badge_path) = certification.badge_path.as_deref() {
        let _ = storage::disk("s3")?.delete(badge_path).await;
    }

    Ok(())
}
