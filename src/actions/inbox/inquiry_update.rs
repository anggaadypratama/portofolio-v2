use crate::models::Inquiry as InquiryModel;
use crate::models::InquiryStatus;
use laravel::model::update;

pub async fn execute(mut inquiry: InquiryModel, status: InquiryStatus) -> laravel::Result<()> {
    update!(inquiry { status }).await.map(|_| ())
}
