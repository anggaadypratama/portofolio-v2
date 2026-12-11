use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Experience, ProjectImage, ProjectLink, Tool};

#[model(route_key = "slug")]
pub struct Project {
    pub id: Uuid,
    pub experience_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub overview: String,
    pub description: String,
    pub start_date: Date,
    pub end_date: Option<Date>,
    #[default]
    pub is_featured: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub experience: BelongsTo<Option<Experience>>,
    #[belongs_to_many(table = "project_tools")]
    pub tools: BelongsToMany<Tool>,
    #[has_many]
    pub links: HasMany<ProjectLink>,
    #[has_many]
    pub images: HasMany<ProjectImage>,
}
