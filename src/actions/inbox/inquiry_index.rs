use crate::models::{Inquiry as InquiryModel, InquiryStatus};

pub async fn execute(status: Option<&str>) -> laravel::Result<Vec<InquiryModel>> {
    let mut query = InquiryModel::query().filter(InquiryModel::deleted_at.is_null());

    if let Some(status) = status.and_then(parse_status) {
        query = query.filter(InquiryModel::status.eq(status));
    }

    query.order_by(InquiryModel::created_at.desc()).get().await
}

fn parse_status(value: &str) -> Option<InquiryStatus> {
    match value {
        "unread" => Some(InquiryStatus::Unread),
        "read" => Some(InquiryStatus::Read),
        "replied" => Some(InquiryStatus::Replied),
        "archived" => Some(InquiryStatus::Archived),
        _ => None,
    }
}
