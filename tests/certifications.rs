mod common;

use app::models::Certification as CertificationModel;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_cannot_manage_certifications(app: Application) {
    app.get("/certifications").await.assert_redirect();
    app.post("/certifications")
        .form([("name", "Sertifikat")])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn admin_certification_pages_render(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let certification = create!(CertificationModel {
        name: "EPRT",
        issuing_organization: "Telkom University",
        issue_date: date(2024, 1, 15),
        expiration_date: None,
        credential_id: Some("EPRT-483"),
        credential_url: Some("https://example.com/verify"),
        badge_url: None,
    })
    .await?;

    app.get("/certifications")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/certifications/Index")
        .has_count("certifications", 1)
        .equals("certifications.0.name", "EPRT");

    app.get("/certifications/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/certifications/Form");

    app.get(format!("/certifications/{}/edit", certification.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/certifications/Form")
        .equals("certification.issuing_organization", "Telkom University");

    Ok(())
}

#[laravel::test]
async fn users_can_create_update_and_delete_a_certification(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/certifications")
        .acting_as(&user)
        .from("/certifications/create")
        .form([
            ("name", "Frontend Certificate"),
            ("issuing_organization", "Contoh Org"),
            ("issue_date", "2024-01-15"),
            ("expiration_date", ""),
            ("credential_id", "CERT-001"),
            ("credential_url", "https://example.com/verify/1"),
            ("badge_url", "https://example.com/badge.png"),
        ])
        .await
        .assert_redirect_to("/certifications");

    let certification = CertificationModel::query()
        .first()
        .await?
        .expect("certification was created");
    assert_eq!(certification.name, "Frontend Certificate");
    assert_eq!(
        certification.credential_url.as_deref(),
        Some("https://example.com/verify/1")
    );
    assert!(certification.expiration_date.is_none());

    app.put(format!("/certifications/{}", certification.id))
        .acting_as(&user)
        .from("/certifications")
        .form([
            ("name", "Frontend Certificate Updated"),
            ("issuing_organization", "Contoh Org"),
            ("issue_date", "2024-01-15"),
            ("expiration_date", "2027-01-15"),
            ("credential_id", ""),
            ("credential_url", ""),
            ("badge_url", ""),
        ])
        .await
        .assert_redirect_to("/certifications");

    let updated = CertificationModel::query()
        .filter(CertificationModel::id.eq(certification.id))
        .first()
        .await?
        .expect("certification still exists");
    assert_eq!(updated.name, "Frontend Certificate Updated");
    assert!(updated.expiration_date.is_some());
    assert!(updated.credential_url.is_none());

    app.delete(format!("/certifications/{}", certification.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/certifications");

    let deleted = CertificationModel::query()
        .filter(CertificationModel::id.eq(certification.id))
        .first()
        .await?
        .expect("certification still exists");
    assert!(deleted.deleted_at.is_some());

    Ok(())
}

#[laravel::test]
async fn certification_validation_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/certifications")
        .acting_as(&user)
        .from("/certifications/create")
        .form([
            ("name", ""),
            ("issuing_organization", ""),
            ("issue_date", "2024-02-01"),
            ("expiration_date", "2024-01-01"),
            ("credential_url", "not-a-url"),
            ("badge_url", "also-not-a-url"),
        ])
        .await
        .assert_redirect_back_with_errors(&[
            "name",
            "issuing_organization",
            "expiration_date",
            "credential_url",
            "badge_url",
        ]);

    app.assert_database_empty("certifications").await;

    Ok(())
}
