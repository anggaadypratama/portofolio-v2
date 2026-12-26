use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    Certification, Contact, Education, Experience, Inquiry, InquiryStatus, Project, SkillCategory, Tool,
};

pub async fn home() -> Redirect {
    Redirect::to("/dashboard")
}

pub async fn admin() -> laravel::Result<Page> {
    show().await
}

pub async fn show() -> laravel::Result<Page> {
    let experiences = Experience::query()
        .filter(Experience::deleted_at.is_null())
        .count()
        .await?;
    let projects = Project::query().filter(Project::deleted_at.is_null()).count().await?;
    let featured_projects = Project::query()
        .filter(Project::deleted_at.is_null() & Project::is_featured.eq(true))
        .count()
        .await?;
    let skill_categories = SkillCategory::query()
        .filter(SkillCategory::deleted_at.is_null())
        .count()
        .await?;
    let tools = Tool::query().filter(Tool::deleted_at.is_null()).count().await?;
    let educations = Education::query()
        .filter(Education::deleted_at.is_null())
        .count()
        .await?;
    let certifications = Certification::query()
        .filter(Certification::deleted_at.is_null())
        .count()
        .await?;
    let contacts = Contact::query().filter(Contact::deleted_at.is_null()).count().await?;

    let unread = Inquiry::query()
        .filter(Inquiry::deleted_at.is_null() & Inquiry::status.eq(InquiryStatus::Unread))
        .count()
        .await?;
    let read = Inquiry::query()
        .filter(Inquiry::deleted_at.is_null() & Inquiry::status.eq(InquiryStatus::Read))
        .count()
        .await?;
    let replied = Inquiry::query()
        .filter(Inquiry::deleted_at.is_null() & Inquiry::status.eq(InquiryStatus::Replied))
        .count()
        .await?;
    let archived = Inquiry::query()
        .filter(Inquiry::deleted_at.is_null() & Inquiry::status.eq(InquiryStatus::Archived))
        .count()
        .await?;

    let recent_inquiries = Inquiry::query()
        .filter(Inquiry::deleted_at.is_null())
        .order_by(Inquiry::created_at.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "admin/Dashboard",
        props! {
            stats => json!({
                "experiences": experiences,
                "projects": projects,
                "featured_projects": featured_projects,
                "skill_categories": skill_categories,
                "tools": tools,
                "educations": educations,
                "certifications": certifications,
                "contacts": contacts,
                "inquiries": {
                    "unread": unread,
                    "read": read,
                    "replied": replied,
                    "archived": archived,
                },
            }),
            recent_inquiries,
        },
    ))
}
