use crate::models::Certification as CertificationModel;
use laravel::model::update;

pub async fn execute(mut certification: CertificationModel) -> laravel::Result<()> {
    update!(certification {
        deleted_at: laravel::now()
    })
    .await
    .map(|_| ())
}
