mod common;

use app::models::Profile as ProfileModel;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_the_profile(app: Application) {
    app.get("/profile").await.assert_redirect();
    app.put("/profile").form([("headline", "x")]).await.assert_redirect();
}

#[laravel::test]
async fn users_can_create_and_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/Profile")
        .has("profile");

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("headline", "Frontend Engineer"),
            ("about", "Membangun antarmuka yang cepat dan aksesibel."),
            ("location", "Bandung, Indonesia"),
        ])
        .await
        .assert_redirect_to("/profile");

    let profile = ProfileModel::query()
        .filter(ProfileModel::user_id.eq(user.id))
        .first()
        .await?
        .expect("profile was created");

    assert_eq!(profile.headline, "Frontend Engineer");
    assert_eq!(profile.location, "Bandung, Indonesia");
    assert_eq!(profile.avatar_url, "");
    assert_eq!(profile.avatar_path, None);

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("headline", "Senior Frontend Engineer"),
            ("about", "Narasi profil yang diperbarui."),
            ("location", "Jakarta, Indonesia"),
        ])
        .await
        .assert_redirect_to("/profile");

    let updated = ProfileModel::query()
        .filter(ProfileModel::user_id.eq(user.id))
        .first()
        .await?
        .expect("profile still exists");

    assert_eq!(updated.headline, "Senior Frontend Engineer");
    assert_eq!(updated.about, "Narasi profil yang diperbarui.");
    assert_eq!(updated.location, "Jakarta, Indonesia");
    assert_eq!(updated.avatar_url, "");
    assert_eq!(updated.avatar_path, None);
    app.assert_database_count("profiles", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_can_create_their_profile_with_an_avatar(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("rustfs")?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .attach("avatar", Attachment::fake_image("avatar.png", 16, 16))
        .form([
            ("headline", "Frontend Engineer"),
            ("about", "Membangun antarmuka yang cepat dan aksesibel."),
            ("location", "Bandung, Indonesia"),
        ])
        .await
        .assert_redirect_to("/profile");

    let profile = ProfileModel::query()
        .filter(ProfileModel::user_id.eq(user.id))
        .first()
        .await?
        .expect("profile was created");

    assert!(
        profile.avatar_url.contains("/rustfs/files/profiles/"),
        "unexpected avatar URL: {}",
        profile.avatar_url
    );
    assert!(profile.avatar_url.ends_with(".png"));
    let avatar_path = profile.avatar_path.as_deref().expect("avatar path is stored");
    assert!(avatar_path.starts_with("files/profiles/"));
    assert!(avatar_path.ends_with(".png"));
    disk.assert_exists(avatar_path).await;

    let files: Vec<String> = disk.all_files("files/profiles").try_collect().await?;
    assert_eq!(files, vec![avatar_path.to_string()]);

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_profile_without_replacing_the_avatar(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("rustfs")?;
    disk.put("files/profiles/old.png", "old avatar").await?;
    create!(ProfileModel {
        user: &user,
        headline: "Old Headline",
        about: "Old about",
        location: "Bandung, Indonesia",
        avatar_url: "https://cdn.example.com/old.png",
        avatar_path: Some("files/profiles/old.png".to_string()),
    })
    .await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("headline", "New Headline"),
            ("about", "New about"),
            ("location", "Jakarta, Indonesia"),
        ])
        .await
        .assert_redirect_to("/profile");

    let updated = ProfileModel::query()
        .filter(ProfileModel::user_id.eq(user.id))
        .first()
        .await?
        .expect("profile still exists");

    assert_eq!(updated.headline, "New Headline");
    assert_eq!(updated.about, "New about");
    assert_eq!(updated.location, "Jakarta, Indonesia");
    assert_eq!(updated.avatar_url, "https://cdn.example.com/old.png");
    assert_eq!(updated.avatar_path.as_deref(), Some("files/profiles/old.png"));
    disk.assert_exists("files/profiles/old.png").await;

    let files: Vec<String> = disk.all_files("files/profiles").try_collect().await?;
    assert_eq!(files, vec!["files/profiles/old.png".to_string()]);

    Ok(())
}

#[laravel::test]
async fn users_can_replace_their_profile_avatar(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("rustfs")?;
    disk.put("files/profiles/old.png", "old avatar").await?;
    create!(ProfileModel {
        user: &user,
        headline: "Frontend Engineer",
        about: "About",
        location: "Bandung, Indonesia",
        avatar_url: "https://cdn.example.com/old.png",
        avatar_path: Some("files/profiles/old.png".to_string()),
    })
    .await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .attach("avatar", Attachment::fake_image("avatar.png", 16, 16))
        .form([
            ("headline", "Frontend Engineer"),
            ("about", "About"),
            ("location", "Bandung, Indonesia"),
        ])
        .await
        .assert_redirect_to("/profile");

    let updated = ProfileModel::query()
        .filter(ProfileModel::user_id.eq(user.id))
        .first()
        .await?
        .expect("profile still exists");

    assert_ne!(updated.avatar_url, "https://cdn.example.com/old.png");
    assert!(
        updated.avatar_url.contains("/rustfs/files/profiles/"),
        "unexpected avatar URL: {}",
        updated.avatar_url
    );
    let new_avatar_path = updated.avatar_path.as_deref().expect("avatar path is stored");
    assert_ne!(new_avatar_path, "files/profiles/old.png");
    disk.assert_missing("files/profiles/old.png").await;
    disk.assert_exists(new_avatar_path).await;

    let files: Vec<String> = disk.all_files("files/profiles").try_collect().await?;
    assert_eq!(files, vec![new_avatar_path.to_string()]);
    app.assert_database_count("profiles", 1).await;

    Ok(())
}

#[laravel::test]
async fn profile_update_validates_input(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("headline", ""), ("about", ""), ("location", "")])
        .await
        .assert_redirect_back_with_errors(&["headline", "about", "location"]);

    app.assert_database_empty("profiles").await;

    Ok(())
}

#[laravel::test]
async fn profile_update_rejects_a_non_image_avatar(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("rustfs")?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .attach("avatar", Attachment::fake("avatar.png", 1))
        .form([
            ("headline", "Frontend Engineer"),
            ("about", "About"),
            ("location", "Bandung, Indonesia"),
        ])
        .await
        .assert_redirect_back_with_errors(&["avatar"]);

    app.assert_database_empty("profiles").await;
    let files: Vec<String> = disk.all_files("files/profiles").try_collect().await?;
    assert!(files.is_empty());

    Ok(())
}
