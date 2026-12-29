use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::dashboard::overview;

pub async fn home() -> Redirect {
    Redirect::to("/dashboard")
}

pub async fn admin() -> laravel::Result<Page> {
    show().await
}

pub async fn show() -> laravel::Result<Page> {
    let (stats, recent_inquiries) = overview::execute().await?;

    Ok(inertia::render(
        "admin/Dashboard",
        props! {
            stats,
            recent_inquiries,
        },
    ))
}
