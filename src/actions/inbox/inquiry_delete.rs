use crate::models::Inquiry as InquiryModel;
use laravel::model::update;

pub async fn execute(mut inquiry: InquiryModel) -> laravel::Result<()> {
    update!(inquiry {
        deleted_at: laravel::now()
    })
    .await
    .map(|_| ())
}
