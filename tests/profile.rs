mod common;

use app::models::Profile as ProfileModel;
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
            ("avatar_url", "https://example.com/avatar.png"),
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
    assert_eq!(profile.avatar_url, "https://example.com/avatar.png");

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("headline", "Senior Frontend Engineer"),
            ("about", "Narasi profil yang diperbarui."),
            ("location", "Jakarta, Indonesia"),
            ("avatar_url", ""),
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
    app.assert_database_count("profiles", 1).await;

    Ok(())
}

#[laravel::test]
async fn profile_update_validates_input(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("headline", ""),
            ("about", ""),
            ("location", ""),
            ("avatar_url", "not-a-url"),
        ])
        .await
        .assert_redirect_back_with_errors(&["headline", "about", "location", "avatar_url"]);

    app.assert_database_empty("profiles").await;

    Ok(())
}
