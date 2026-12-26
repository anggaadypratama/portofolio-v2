use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, TwitterCard};
use laravel::{Application, model};

use crate::http::middleware::example_middleware;
use crate::http::middleware::handle_inertia_request;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .api_prefix("/api/v1")
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            middleware.web(|web| {
                web.append(example_middleware);
                web.append(laravel::inertia::middleware(
                    handle_inertia_request::HandleInertiaRequests,
                ));
            });
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .description("Situs portofolio pribadi: profil, pengalaman kerja, proyek, keterampilan, pendidikan, sertifikasi, dan kontak.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .twitter_card(TwitterCard::SummaryLargeImage),
            );
        })
}

pub fn create() -> Application {
    configure().create()
}
