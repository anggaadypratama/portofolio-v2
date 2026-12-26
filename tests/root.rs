mod common;

use laravel::testing::prelude::*;

#[laravel::test]
async fn the_root_path_redirects_to_the_dashboard(app: Application) {
    app.get("/").await.assert_redirect_to("/dashboard");
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_the_root_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_public_landing_and_project_pages_are_gone(app: Application) {
    app.get("/projects/nusantara-learning-platform")
        .await
        .assert_status(405);
    app.post("/inquiries")
        .form([
            ("sender_name", "Sari"),
            ("sender_email", "sari@example.com"),
            ("message", "Pesan dari landing page yang sudah dihapus."),
        ])
        .await
        .assert_status(405);
}
