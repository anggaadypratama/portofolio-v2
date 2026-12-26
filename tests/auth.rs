use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/auth/login").await.assert_inertia().component("auth/login");
}

#[laravel::test]
async fn guests_are_redirected_from_the_login_page_when_authenticated(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;

    app.get("/auth/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn users_can_sign_in(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;

    app.post("/auth/login")
        .form([("email", "Taylor@Example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_are_rejected(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;

    app.post("/auth/login")
        .from("/auth/login")
        .form([("email", "taylor@example.com"), ("password", "wrong-password")])
        .await
        .assert_redirect_back()
        .assert_invalid_in("login", &["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_sign_out(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password_hash: "password",
    })
    .await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/auth/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_sign_out(app: Application) {
    app.post("/logout").await.assert_redirect();
}
