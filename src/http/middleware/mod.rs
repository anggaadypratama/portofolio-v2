use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub mod handle_inertia_request;
#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
