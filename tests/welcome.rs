use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_endpoint_responds(app: Application) {
    app.get("/").await.assert_ok();
}
