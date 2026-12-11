use laravel::model::{HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Tool;

#[model]
pub struct SkillCategory {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub display_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many(foreign_key = "category_id")]
    pub tools: HasMany<Tool>,
}
