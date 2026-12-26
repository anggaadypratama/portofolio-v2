use std::collections::HashSet;

use app::models::Contact as ContactModel;
use app::models::User;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;

#[laravel::test]
#[ignore = "requires a running RustFS configured by .env"]
async fn contacts_are_uploaded_to_real_rustfs(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;
    let disk = storage::disk("rustfs")?;

    let before: HashSet<String> = disk
        .all_files("files/contacts")
        .try_collect::<Vec<_>>()
        .await?
        .into_iter()
        .collect();

    app.post("/contacts")
        .acting_as(&user)
        .attach("icon", Attachment::fake_image("icon.png", 16, 16))
        .form([
            ("username", "Real S3 Check"),
            ("platform", "RustFS"),
            ("url", "https://example.com/real-s3-check"),
            ("is_active", "false"),
            ("display_order", "9"),
        ])
        .await
        .assert_redirect_to("/contacts");

    app.assert_database_count("contacts", 1).await;

    let contact = ContactModel::query().first().await?.expect("contact was created");

    let after: Vec<String> = disk.all_files("files/contacts").try_collect().await?;
    let created: Vec<String> = after.into_iter().filter(|path| !before.contains(path)).collect();

    assert_eq!(created.len(), 1, "expected exactly one new object in RustFS");
    let path = &created[0];

    assert!(disk.exists(path).await?, "uploaded icon should exist in RustFS");
    let metadata = disk.metadata(path).await?;
    assert!(metadata.size > 0, "uploaded icon should not be empty");
    assert!(
        contact.icon_url.contains(path.as_str()),
        "icon_url `{}` should contain uploaded key `{path}`",
        contact.icon_url
    );

    disk.delete(path).await?;
    assert!(disk.missing(path).await?, "uploaded icon should be deleted");

    Ok(())
}
