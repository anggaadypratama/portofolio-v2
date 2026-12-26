use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::inbox::{inquiry_delete, inquiry_update};
use crate::models::Inquiry as InquiryModel;
use crate::models::InquiryStatus;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateInquiryInput {
    #[validate(required, one_of([
        InquiryStatus::Unread,
        InquiryStatus::Read,
        InquiryStatus::Replied,
        InquiryStatus::Archived,
    ]))]
    status: InquiryStatus,
}

#[laravel::query]
pub struct InquiryFilters {
    pub status: Option<String>,
}

pub async fn index(Query(filters): Query<InquiryFilters>) -> laravel::Result<Page> {
    let mut query = InquiryModel::query().filter(InquiryModel::deleted_at.is_null());

    if let Some(status) = filters.status.as_deref().and_then(parse_status) {
        query = query.filter(InquiryModel::status.eq(status));
    }

    let inquiries = query.order_by(InquiryModel::created_at.desc()).get().await?;

    Ok(inertia::render(
        "admin/inquiries/Index",
        props! {
            inquiries,
            filter => filters.status.unwrap_or_default(),
        },
    ))
}

pub async fn show(inquiry: InquiryModel) -> laravel::Result<Page> {
    laravel::abort_if(inquiry.deleted_at.is_some(), 404)?;

    Ok(inertia::render("admin/inquiries/Show", props! { inquiry }))
}

pub async fn update(inquiry: InquiryModel, Valid(form): Valid<UpdateInquiryInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(inquiry.deleted_at.is_some(), 404)?;

    inquiry_update::execute(inquiry, form.status).await?;

    inertia::flash("toast", "Status pesan diperbarui.")?;

    Ok(Redirect::back())
}

pub async fn destroy(inquiry: InquiryModel) -> laravel::Result<Redirect> {
    laravel::abort_if(inquiry.deleted_at.is_some(), 404)?;

    inquiry_delete::execute(inquiry).await?;

    inertia::flash("toast", "Pesan dipindahkan ke arsip terhapus.")?;

    Ok(redirect!(crate::http::handlers::inbox::inquiry::index))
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
