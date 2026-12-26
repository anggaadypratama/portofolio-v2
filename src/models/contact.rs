use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Contact {
    pub id: Uuid,
    pub platform: String,
    pub username: Option<String>,
    pub url: String,
    pub icon_url: String,
    pub icon_path: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub display_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}
