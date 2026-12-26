use app::models::Contact as ContactModel;
use app::models::User;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_contact_pages_render(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
    })
    .await?;

    app.get("/contacts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/contacts/Index")
        .has_count("contacts", 1)
        .equals("contacts.0.platform", "GitHub");

    app.get("/contacts/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/contacts/Form")
        .has("contact");

    app.get(format!("/contacts/{}/edit", contact.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/contacts/Form")
        .equals("contact.platform", "GitHub");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_view_contact_admin_pages(app: Application) {
    app.get("/contacts").await.assert_redirect();
    app.get("/contacts/create").await.assert_redirect();
}

#[laravel::test]
async fn contacts_reject_invalid_input(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::fake("rustfs")?;

    app.post("/contacts")
        .acting_as(&user)
        .from("/contacts")
        .attach("icon", Attachment::fake_image("icon.png", 16, 16))
        .form([
            ("username", "angga"),
            ("platform", "github"),
            ("url", "not-a-url"),
            ("display_order", "-1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["url", "display_order"]);

    let files: Vec<String> = disk.all_files("files/contacts").try_collect().await?;
    assert!(files.is_empty());
    app.assert_database_empty("contacts").await;

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_contact(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::fake("rustfs")?;

    app.post("/contacts")
        .acting_as(&user)
        .attach("icon", Attachment::fake_image("icon.png", 16, 16))
        .form([
            ("username", "Angga Pratama"),
            ("platform", "GitHub"),
            ("url", "https://github.com/angga"),
            ("is_active", "false"),
            ("display_order", "3"),
        ])
        .await
        .assert_redirect_to("/contacts");

    app.assert_database_count("contacts", 1).await;

    let contact = ContactModel::query().first().await?.expect("contact was created");

    assert_eq!(contact.platform, "GitHub");
    assert_eq!(contact.username.as_deref(), Some("Angga Pratama"));
    assert_eq!(contact.url, "https://github.com/angga");
    assert!(!contact.is_active);
    assert_eq!(contact.display_order, 3);
    assert!(
        contact.icon_url.contains("/rustfs/files/contacts/"),
        "unexpected icon URL: {}",
        contact.icon_url
    );
    assert!(contact.icon_url.ends_with(".png"));
    let icon_path = contact.icon_path.as_deref().expect("icon path is stored");
    assert!(icon_path.starts_with("files/contacts/"));
    assert!(icon_path.ends_with(".png"));
    disk.assert_exists(icon_path).await;

    let files: Vec<String> = disk.all_files("files/contacts").try_collect().await?;
    assert_eq!(files.len(), 1);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_update_a_contact(app: Application) -> laravel::Result<()> {
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
    })
    .await?;

    app.put(format!("/contacts/{}", contact.id))
        .form([
            ("username", "New Name"),
            ("platform", "GitLab"),
            ("url", "https://gitlab.com/new"),
        ])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn users_can_update_a_contact_without_replacing_the_icon(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::fake("rustfs")?;
    disk.put("files/contacts/old.png", "old icon").await?;
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
        icon_path: Some("files/contacts/old.png".to_string()),
    })
    .await?;

    app.put(format!("/contacts/{}", contact.id))
        .acting_as(&user)
        .form([
            ("username", "New Name"),
            ("platform", "GitLab"),
            ("url", "https://gitlab.com/new"),
            ("is_active", "false"),
            ("display_order", "5"),
        ])
        .await
        .assert_redirect_to("/contacts");

    let updated = ContactModel::query()
        .filter(ContactModel::id.eq(contact.id))
        .first()
        .await?
        .expect("contact still exists");

    assert_eq!(updated.platform, "GitLab");
    assert_eq!(updated.username.as_deref(), Some("New Name"));
    assert_eq!(updated.url, "https://gitlab.com/new");
    assert!(!updated.is_active);
    assert_eq!(updated.display_order, 5);
    assert_eq!(updated.icon_url, "https://cdn.example.com/old.png");
    assert_eq!(updated.icon_path.as_deref(), Some("files/contacts/old.png"));
    disk.assert_exists("files/contacts/old.png").await;

    let files: Vec<String> = disk.all_files("files/contacts").try_collect().await?;
    assert_eq!(files, vec!["files/contacts/old.png".to_string()]);

    Ok(())
}

#[laravel::test]
async fn users_can_update_a_contact_and_replace_the_icon(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::fake("rustfs")?;
    disk.put("files/contacts/old.png", "old icon").await?;
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
        icon_path: Some("files/contacts/old.png".to_string()),
    })
    .await?;

    app.put(format!("/contacts/{}", contact.id))
        .acting_as(&user)
        .attach("icon", Attachment::fake_image("icon.png", 16, 16))
        .form([
            ("username", "New Name"),
            ("platform", "GitLab"),
            ("url", "https://gitlab.com/new"),
        ])
        .await
        .assert_redirect_to("/contacts");

    let updated = ContactModel::query()
        .filter(ContactModel::id.eq(contact.id))
        .first()
        .await?
        .expect("contact still exists");

    assert_eq!(updated.platform, "GitLab");
    assert_eq!(updated.username.as_deref(), Some("New Name"));
    assert_eq!(updated.url, "https://gitlab.com/new");
    assert_ne!(updated.icon_url, "https://cdn.example.com/old.png");
    assert!(
        updated.icon_url.contains("/rustfs/files/contacts/"),
        "unexpected icon URL: {}",
        updated.icon_url
    );
    assert!(updated.icon_url.ends_with(".png"));
    let new_icon_path = updated.icon_path.as_deref().expect("icon path is stored");
    assert_ne!(new_icon_path, "files/contacts/old.png");
    disk.assert_missing("files/contacts/old.png").await;
    disk.assert_exists(new_icon_path).await;

    let files: Vec<String> = disk.all_files("files/contacts").try_collect().await?;
    assert_eq!(files, vec![new_icon_path.to_string()]);

    Ok(())
}

#[laravel::test]
async fn contacts_reject_invalid_input_on_update(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::fake("rustfs")?;
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
    })
    .await?;

    app.put(format!("/contacts/{}", contact.id))
        .acting_as(&user)
        .from("/contacts")
        .form([
            ("username", "New Name"),
            ("platform", "GitLab"),
            ("url", "not-a-url"),
            ("display_order", "-1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["url", "display_order"]);

    let unchanged = ContactModel::query()
        .filter(ContactModel::id.eq(contact.id))
        .first()
        .await?
        .expect("contact still exists");

    assert_eq!(unchanged.platform, "GitHub");
    assert_eq!(unchanged.username.as_deref(), Some("Old Name"));
    assert_eq!(unchanged.url, "https://github.com/old");
    assert_eq!(unchanged.icon_url, "https://cdn.example.com/old.png");

    let files: Vec<String> = disk.all_files("files/contacts").try_collect().await?;
    assert!(files.is_empty());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_delete_a_contact(app: Application) -> laravel::Result<()> {
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
    })
    .await?;

    app.delete(format!("/contacts/{}", contact.id)).await.assert_redirect();

    let unchanged = ContactModel::query()
        .filter(ContactModel::id.eq(contact.id))
        .first()
        .await?
        .expect("contact still exists");

    assert!(unchanged.deleted_at.is_none());

    Ok(())
}

#[laravel::test]
async fn users_can_delete_a_contact(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::fake("rustfs")?;
    disk.put("files/contacts/old.png", "old icon").await?;
    let contact = create!(ContactModel {
        platform: "GitHub",
        username: Some("Old Name"),
        url: "https://github.com/old",
        icon_url: "https://cdn.example.com/old.png",
        icon_path: Some("files/contacts/old.png".to_string()),
    })
    .await?;

    app.delete(format!("/contacts/{}", contact.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/contacts");

    let deleted = ContactModel::query()
        .filter(ContactModel::id.eq(contact.id))
        .first()
        .await?
        .expect("contact still exists");

    assert!(deleted.deleted_at.is_some());
    disk.assert_missing("files/contacts/old.png").await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_missing_contact_returns_not_found(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;

    app.delete("/contacts/00000000-0000-0000-0000-000000000000")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
