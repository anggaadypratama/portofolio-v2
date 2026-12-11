use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Project;

#[model]
pub struct ProjectLink {
    pub id: Uuid,
    pub project_id: Uuid,
    pub label: String,
    pub url: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub project: BelongsTo<Project>,
}
