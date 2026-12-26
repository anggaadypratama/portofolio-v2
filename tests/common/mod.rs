#![allow(dead_code)]

use app::models::User;
use laravel::model::create;

pub async fn admin() -> laravel::Result<User> {
    create!(User {
        name: "Admin User",
        email: "admin@example.com",
        password_hash: "password",
    })
    .await
}

pub async fn user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Test User",
        email: email,
        password_hash: "password",
    })
    .await
}
