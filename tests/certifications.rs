mod common;

use app::models::Certification as CertificationModel;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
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

    let page = app
        .get(format!("/certifications?certification_id={}", certification.id))
        .acting_as(&user)
        .await
        .assert_inertia();

    page.component("admin/certifications/Index")
        .has_count("certifications", 1)
        .missing("certification");

    page.reload_only(&["certification"])
        .await
        .equals("certification.name", "EPRT")
        .missing("certifications");

    Ok(())
}

#[laravel::test]
async fn users_can_create_update_and_delete_a_certification(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("s3")?;

    app.post("/certifications")
        .acting_as(&user)
        .from("/certifications")
        .attach("badge", Attachment::fake_image("badge.png", 16, 16))
        .form([
            ("name", "Frontend Certificate"),
            ("issuing_organization", "Contoh Org"),
            ("issue_date", "2024-01-15"),
            ("expiration_date", ""),
            ("credential_id", "CERT-001"),
            ("credential_url", "https://example.com/verify/1"),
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
    assert!(
        certification
            .badge_url
            .as_deref()
            .is_some_and(|url| url.contains("/s3/files/certifications/")),
        "unexpected badge URL: {:?}",
        certification.badge_url
    );
    let first_badge_path = certification
        .badge_path
        .as_deref()
        .expect("badge path is stored")
        .to_string();
    assert!(first_badge_path.starts_with("files/certifications/"));
    disk.assert_exists(&first_badge_path).await;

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
    assert_eq!(updated.badge_url, certification.badge_url);
    assert_eq!(updated.badge_path.as_deref(), Some(first_badge_path.as_str()));
    disk.assert_exists(&first_badge_path).await;

    app.put(format!("/certifications/{}", certification.id))
        .acting_as(&user)
        .from("/certifications")
        .attach("badge", Attachment::fake_image("badge-new.png", 16, 16))
        .form([
            ("name", "Frontend Certificate Updated"),
            ("issuing_organization", "Contoh Org"),
            ("issue_date", "2024-01-15"),
            ("expiration_date", "2027-01-15"),
            ("credential_id", ""),
            ("credential_url", ""),
        ])
        .await
        .assert_redirect_to("/certifications");

    let replaced = CertificationModel::query()
        .filter(CertificationModel::id.eq(certification.id))
        .first()
        .await?
        .expect("certification still exists");
    assert_ne!(replaced.badge_url, certification.badge_url);
    let replacement_badge_path = replaced
        .badge_path
        .as_deref()
        .expect("replacement badge path")
        .to_string();
    assert_ne!(replacement_badge_path, first_badge_path);
    disk.assert_missing(&first_badge_path).await;
    disk.assert_exists(&replacement_badge_path).await;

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
            ("remove_badge", "1"),
        ])
        .await
        .assert_redirect_to("/certifications");

    let cleared = CertificationModel::query()
        .filter(CertificationModel::id.eq(certification.id))
        .first()
        .await?
        .expect("certification still exists");
    assert!(cleared.badge_url.is_none());
    assert!(cleared.badge_path.is_none());
    disk.assert_missing(&replacement_badge_path).await;

    app.put(format!("/certifications/{}", certification.id))
        .acting_as(&user)
        .from("/certifications")
        .attach("badge", Attachment::fake_image("badge-final.png", 16, 16))
        .form([
            ("name", "Frontend Certificate Updated"),
            ("issuing_organization", "Contoh Org"),
            ("issue_date", "2024-01-15"),
            ("expiration_date", "2027-01-15"),
            ("credential_id", ""),
            ("credential_url", ""),
        ])
        .await
        .assert_redirect_to("/certifications");

    let with_badge = CertificationModel::query()
        .filter(CertificationModel::id.eq(certification.id))
        .first()
        .await?
        .expect("certification still exists");
    let final_badge_path = with_badge
        .badge_path
        .as_deref()
        .expect("badge path is stored")
        .to_string();
    disk.assert_exists(&final_badge_path).await;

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
    disk.assert_missing(&final_badge_path).await;

    Ok(())
}

#[laravel::test]
async fn certification_validation_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.post("/certifications")
        .acting_as(&user)
        .from("/certifications")
        .attach("badge", Attachment::fake("badge.png", 1))
        .form([
            ("name", ""),
            ("issuing_organization", ""),
            ("issue_date", "2024-02-01"),
            ("expiration_date", "2024-01-01"),
            ("credential_url", "not-a-url"),
        ])
        .await
        .assert_redirect_back_with_errors(&[
            "name",
            "issuing_organization",
            "expiration_date",
            "credential_url",
            "badge",
        ]);

    app.assert_database_empty("certifications").await;

    Ok(())
}
