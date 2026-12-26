mod common;

use app::models::{Contact, Experience, Inquiry as InquiryModel, Project as ProjectModel, SkillCategory, Tool};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_are_redirected_from_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect();
    app.get("/admin").await.assert_redirect();
}

#[laravel::test]
async fn dashboard_shows_content_and_inquiry_summary(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    create!(Experience {
        company_name: "PT Contoh",
        role_title: "Frontend Engineer",
        employment_type: "Penuh waktu",
        start_date: date(2023, 1, 1),
        end_date: None,
        description: "Membangun produk web.",
    })
    .await?;

    create!(ProjectModel {
        title: "Proyek Unggulan",
        slug: "proyek-unggulan-dashboard",
        overview: "Ringkasan",
        description: "Deskripsi",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: true,
        experience_id: None,
    })
    .await?;

    let category = create!(SkillCategory {
        name: "Frontend",
        display_order: 1,
    })
    .await?;
    create!(Tool {
        category_id: category.id,
        name: "Svelte",
        icon_url: "https://example.com/svelte.svg",
    })
    .await?;
    create!(Contact {
        platform: "GitHub",
        username: Some("angga"),
        url: "https://github.com/angga",
        icon_url: "https://example.com/github.svg",
        is_active: true,
        display_order: 0,
    })
    .await?;

    create!(InquiryModel {
        sender_name: "Sari",
        sender_email: "sari@example.com",
        subject: Some("Peluang"),
        message: "Pesan pertama.",
    })
    .await?;
    create!(InquiryModel {
        sender_name: "Budi",
        sender_email: "budi@example.com",
        subject: Some("Kolaborasi"),
        message: "Pesan kedua.",
        status: app::models::InquiryStatus::Replied,
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("stats.experiences", 1)
        .equals("stats.projects", 1)
        .equals("stats.featured_projects", 1)
        .equals("stats.skill_categories", 1)
        .equals("stats.tools", 1)
        .equals("stats.contacts", 1)
        .equals("stats.inquiries.unread", 1)
        .equals("stats.inquiries.replied", 1)
        .equals("stats.inquiries.read", 0)
        .has_count("recent_inquiries", 2)
        .equals("recent_inquiries.0.sender_name", "Budi");

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/Dashboard");

    Ok(())
}
