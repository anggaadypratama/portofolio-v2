use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, inbox, person, practice, works};

pub fn routes(route: &mut Router) {
    route.get("/", dashboard::home);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.prefix("/auth").group(|auth_route| {
            auth_route.get("/login", auth::login::show);
            auth_route.post("/login", auth::login::store);
        });
    });

    route
        .middleware(Authenticate)
        .with_head(Head::new().hidden_from_robots())
        .group(|route| {
            route.post("/logout", auth::logout::store);
            route
                .get("/admin", dashboard::admin)
                .with_head(Head::new().title("Dashboard"));
            route
                .get("/dashboard", dashboard::show)
                .with_head(Head::new().title("Dashboard"));

            route.prefix("/profile").group(|route| {
                route
                    .get("/", person::profile::edit)
                    .with_head(Head::new().title("Profil"));
                route.put("/", person::profile::update);
            });

            route.prefix("/experiences").group(|route| {
                route
                    .get("/", works::experience::index)
                    .with_head(Head::new().title("Pengalaman"));
                route.post("/", works::experience::store);
                route.put("/{experience}", works::experience::update);
                route.delete("/{experience}", works::experience::destroy);
            });

            route.prefix("/projects").group(|route| {
                route
                    .get("/", works::project::index)
                    .with_head(Head::new().title("Proyek"));
                route.post("/", works::project::store);
                route.put("/{project}", works::project::update);
                route.delete("/{project}", works::project::destroy);
                route.post("/{project}/links", works::project_link::store);
                route.delete("/{project}/links/{project_link}", works::project_link::destroy);
                route.post("/{project}/images", works::project_image::store);
                route.put("/{project}/images/{project_image}", works::project_image::update);
                route.delete("/{project}/images/{project_image}", works::project_image::destroy);
            });

            route.prefix("/skills/categories").group(|route| {
                route
                    .get("/", practice::skills::category::index)
                    .with_head(Head::new().title("Kategori keterampilan"));
                route.post("/", practice::skills::category::store);
                route.put("/{skill_category}", practice::skills::category::update);
                route.delete("/{skill_category}", practice::skills::category::destroy);
            });

            route.prefix("/skills/tools").group(|route| {
                route
                    .get("/", practice::skills::tool::index)
                    .with_head(Head::new().title("Tools"));
                route.post("/", practice::skills::tool::store);
                route.put("/{tool}", practice::skills::tool::update);
                route.delete("/{tool}", practice::skills::tool::destroy);
            });

            route.prefix("/educations").group(|route| {
                route
                    .get("/", practice::education::index)
                    .with_head(Head::new().title("Pendidikan"));
                route.post("/", practice::education::store);
                route.put("/{education}", practice::education::update);
                route.delete("/{education}", practice::education::destroy);
            });

            route.prefix("/certifications").group(|route| {
                route
                    .get("/", practice::certification::index)
                    .with_head(Head::new().title("Sertifikasi"));
                route.post("/", practice::certification::store);
                route.put("/{certification}", practice::certification::update);
                route.delete("/{certification}", practice::certification::destroy);
            });

            route.prefix("/contacts").group(|route| {
                route
                    .get("/", person::contact::index)
                    .with_head(Head::new().title("Kontak"));
                route.post("/", person::contact::store);
                route.put("/{contact}", person::contact::update);
                route.delete("/{contact}", person::contact::destroy);
            });

            route.prefix("/inquiries").group(|route| {
                route
                    .get("/", inbox::inquiry::index)
                    .with_head(Head::new().title("Kotak masuk"));
                route
                    .get("/{inquiry}", inbox::inquiry::show)
                    .with_head(Head::new().title("Detail pesan"));
                route.put("/{inquiry}", inbox::inquiry::update);
                route.delete("/{inquiry}", inbox::inquiry::destroy);
            });
        });

    route.fallback(async || laravel::abort(404));
}
