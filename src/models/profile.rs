use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Profile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub headline: String,
    pub about: String,
    pub location: String,
    pub avatar_url: String,
    pub avatar_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
