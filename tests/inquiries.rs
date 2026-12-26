mod common;

use app::models::{Inquiry as InquiryModel, InquiryStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_the_inbox(app: Application) {
    app.get("/inquiries").await.assert_redirect();
    app.get("/inquiries/00000000-0000-0000-0000-000000000000")
        .await
        .assert_redirect();
}

#[laravel::test]
async fn admin_can_manage_inquiry_status_and_delete(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let automated = create!(InquiryModel {
        sender_name: "Budi",
        sender_email: "budi@example.com",
        subject: Some("Kolaborasi"),
        message: "Isi pesan pertama.",
        status: InquiryStatus::Read,
    })
    .await?;
    let unread = create!(InquiryModel {
        sender_name: "Maya",
        sender_email: "maya@example.com",
        subject: None,
        message: "Isi pesan kedua.",
        status: InquiryStatus::Unread,
    })
    .await?;
    let replied = create!(InquiryModel {
        sender_name: "Andi",
        sender_email: "andi@example.com",
        subject: Some("Selesai"),
        message: "Isi pesan ketiga.",
        status: InquiryStatus::Replied,
    })
    .await?;

    app.get("/inquiries")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/inquiries/Index")
        .equals("filter", "")
        .has_count("inquiries", 3);

    app.get("/inquiries?status=unread")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/inquiries/Index")
        .equals("filter", "unread")
        .has_count("inquiries", 1)
        .equals("inquiries.0.sender_name", "Maya");

    app.get(format!("/inquiries/{}", unread.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/inquiries/Show")
        .equals("inquiry.sender_name", "Maya");

    app.put(format!("/inquiries/{}", unread.id))
        .acting_as(&user)
        .from(&format!("/inquiries/{}", unread.id))
        .form([("status", "replied")])
        .await
        .assert_redirect_back();

    let updated = InquiryModel::query()
        .filter(InquiryModel::id.eq(unread.id))
        .first()
        .await?
        .expect("inquiry still exists");
    assert_eq!(updated.status, InquiryStatus::Replied);

    app.put(format!("/inquiries/{}", automated.id))
        .acting_as(&user)
        .from(&format!("/inquiries/{}", automated.id))
        .form([("status", "invalid-status")])
        .await
        .assert_redirect_back_with_errors(&["status"]);

    app.delete(format!("/inquiries/{}", replied.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/inquiries");

    let deleted = InquiryModel::query()
        .filter(InquiryModel::id.eq(replied.id))
        .first()
        .await?
        .expect("inquiry still exists");
    assert!(deleted.deleted_at.is_some());

    app.get(format!("/inquiries/{}", replied.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.get("/inquiries")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("inquiries", 2);

    Ok(())
}
