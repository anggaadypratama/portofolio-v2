use crate::models::Education as EducationModel;
use laravel::model::update;

pub async fn execute(mut education: EducationModel) -> laravel::Result<()> {
    update!(education {
        deleted_at: laravel::now()
    })
    .await
    .map(|_| ())
}
