mod common;

use app::models::Education as EducationModel;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_cannot_manage_educations(app: Application) {
    app.get("/educations").await.assert_redirect();
    app.post("/educations")
        .form([("institution_name", "Kampus")])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn admin_education_pages_render(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let education = create!(EducationModel {
        institution_name: "Telkom University",
        degree: "Sarjana Terapan (D4)",
        field_of_study: "Teknologi Rekayasa Multimedia",
        start_date: date(2020, 9, 1),
        end_date: Some(date(2024, 8, 31)),
        gpa: Some("3.9/4.0"),
        description: Some("Fokus pada rekayasa multimedia."),
    })
    .await?;

    app.get("/educations")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/educations/Index")
        .has_count("educations", 1)
        .equals("educations.0.institution_name", "Telkom University");

    let page = app
        .get(format!("/educations?education_id={}", education.id))
        .acting_as(&user)
        .await
        .assert_inertia();

    page.component("admin/educations/Index")
        .has_count("educations", 1)
        .missing("education");

    page.reload_only(&["education"])
        .await
        .equals("education.institution_name", "Telkom University")
        .missing("educations");

    Ok(())
}

#[laravel::test]
async fn users_can_create_update_and_delete_an_education(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/educations")
        .acting_as(&user)
        .from("/educations")
        .form([
            ("institution_name", "Telkom University"),
            ("degree", "Sarjana Terapan (D4)"),
            ("field_of_study", "Teknologi Rekayasa Multimedia"),
            ("start_date", "2020-09-01"),
            ("end_date", "2024-08-31"),
            ("gpa", "3.9/4.0"),
            ("description", "Tugas akhir blockchain."),
        ])
        .await
        .assert_redirect_to("/educations");

    let education = EducationModel::query().first().await?.expect("education was created");
    assert_eq!(education.institution_name, "Telkom University");
    assert_eq!(education.gpa.as_deref(), Some("3.9/4.0"));

    app.put(format!("/educations/{}", education.id))
        .acting_as(&user)
        .from("/educations")
        .form([
            ("institution_name", "Telkom University Bandung"),
            ("degree", "Sarjana Terapan (D4)"),
            ("field_of_study", "Teknologi Rekayasa Multimedia"),
            ("start_date", "2020-09-01"),
            ("end_date", ""),
            ("gpa", ""),
            ("description", ""),
        ])
        .await
        .assert_redirect_to("/educations");

    let updated = EducationModel::query()
        .filter(EducationModel::id.eq(education.id))
        .first()
        .await?
        .expect("education still exists");
    assert_eq!(updated.institution_name, "Telkom University Bandung");
    assert!(updated.end_date.is_none());
    assert!(updated.gpa.is_none());
    assert!(updated.description.is_none());

    app.delete(format!("/educations/{}", education.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/educations");

    let deleted = EducationModel::query()
        .filter(EducationModel::id.eq(education.id))
        .first()
        .await?
        .expect("education still exists");
    assert!(deleted.deleted_at.is_some());

    app.get("/educations")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/educations/Index")
        .has_count("educations", 0);

    Ok(())
}

#[laravel::test]
async fn education_validation_rejects_invalid_dates(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/educations")
        .acting_as(&user)
        .from("/educations")
        .form([
            ("institution_name", ""),
            ("degree", ""),
            ("field_of_study", ""),
            ("start_date", "2024-02-01"),
            ("end_date", "2024-01-01"),
        ])
        .await
        .assert_redirect_back_with_errors(&["institution_name", "degree", "field_of_study", "end_date"]);

    app.assert_database_empty("educations").await;

    Ok(())
}
