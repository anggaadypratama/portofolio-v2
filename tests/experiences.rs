mod common;

use app::models::{Experience as ExperienceModel, Project as ProjectModel};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_cannot_manage_experiences(app: Application) {
    app.get("/experiences").await.assert_redirect();
    app.post("/experiences")
        .form([("company_name", "PT Contoh")])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn admin_experience_pages_render(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let experience = create!(ExperienceModel {
        company_name: "PT Contoh",
        role_title: "Frontend Engineer",
        employment_type: "Penuh waktu",
        start_date: date(2024, 1, 1),
        end_date: None,
        description: "Membangun produk web.",
    })
    .await?;

    app.get("/experiences")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/experiences/Index")
        .has_count("experiences", 1)
        .equals("experiences.0.company_name", "PT Contoh");

    let page = app
        .get(format!("/experiences?experience_id={}", experience.id))
        .acting_as(&user)
        .await
        .assert_inertia();

    page.component("admin/experiences/Index")
        .has_count("experiences", 1)
        .equals("experiences.0.company_name", "PT Contoh")
        .missing("experience");

    page.reload_only(&["experience"])
        .await
        .equals("experience.role_title", "Frontend Engineer")
        .missing("experiences");

    Ok(())
}

#[laravel::test]
async fn users_can_create_update_and_delete_an_experience(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/experiences")
        .acting_as(&user)
        .from("/experiences")
        .form([
            ("company_name", "PT Contoh"),
            ("role_title", "Frontend Engineer"),
            ("employment_type", "Penuh waktu"),
            ("start_date", "2023-09-01"),
            ("end_date", ""),
            ("description", "Membangun antarmuka produk."),
        ])
        .await
        .assert_redirect_to("/experiences");

    let experience = ExperienceModel::query().first().await?.expect("experience was created");
    assert_eq!(experience.company_name, "PT Contoh");
    assert_eq!(experience.role_title, "Frontend Engineer");
    assert!(experience.end_date.is_none());

    app.put(format!("/experiences/{}", experience.id))
        .acting_as(&user)
        .from("/experiences")
        .form([
            ("company_name", "PT Contoh Baru"),
            ("role_title", "Lead Frontend Engineer"),
            ("employment_type", "Kontrak"),
            ("start_date", "2023-09-01"),
            ("end_date", "2025-12-31"),
            ("description", "Memimpin tim frontend."),
        ])
        .await
        .assert_redirect_to("/experiences");

    let updated = ExperienceModel::query()
        .filter(ExperienceModel::id.eq(experience.id))
        .first()
        .await?
        .expect("experience still exists");
    assert_eq!(updated.company_name, "PT Contoh Baru");
    assert_eq!(updated.role_title, "Lead Frontend Engineer");
    assert_eq!(updated.employment_type, "Kontrak");
    assert!(updated.end_date.is_some());

    let project = create!(ProjectModel {
        title: "Proyek Terkait",
        slug: "proyek-terkait",
        overview: "Ringkasan",
        description: "Deskripsi",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: false,
        experience_id: Some(updated.id),
    })
    .await?;

    app.delete(format!("/experiences/{}", updated.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/experiences");

    let deleted = ExperienceModel::query()
        .filter(ExperienceModel::id.eq(experience.id))
        .first()
        .await?
        .expect("experience still exists");
    assert!(deleted.deleted_at.is_some());

    let project = ProjectModel::query()
        .filter(ProjectModel::id.eq(project.id))
        .first()
        .await?
        .expect("project still exists");
    assert!(project.experience_id.is_none());

    Ok(())
}

#[laravel::test]
async fn experiences_validate_input(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/experiences")
        .acting_as(&user)
        .from("/experiences")
        .form([
            ("company_name", ""),
            ("role_title", ""),
            ("employment_type", ""),
            ("start_date", "2024-02-01"),
            ("end_date", "2024-01-01"),
            ("description", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&[
            "company_name",
            "role_title",
            "employment_type",
            "end_date",
            "description",
        ]);

    app.assert_database_empty("experiences").await;

    Ok(())
}
