use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Project, SkillCategory};

#[model]
pub struct Tool {
    pub id: Uuid,
    pub category_id: Uuid,
    pub name: String,
    pub icon_url: String,
    pub icon_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub category: BelongsTo<SkillCategory>,
    #[belongs_to_many(table = "project_tools")]
    pub projects: BelongsToMany<Project>,
}
