use laravel::db;
use laravel::prelude::*;
use serde_json::json;

pub async fn show() -> Response {
    match db::query!("SELECT 1").statement().await {
        Ok(_) => Json(json!({ "status": "ok" })).into_response(),
        Err(error) => {
            tracing::error!(error = %error, "Health check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "unhealthy", "error": error.to_string() })),
            )
                .into_response()
        }
    }
}
