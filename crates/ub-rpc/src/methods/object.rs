use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct GetObjectResponse { pub found: bool, pub id: Option<String> }

pub async fn get_object(axum::extract::Path(id): axum::extract::Path<String>) -> Json<GetObjectResponse> {
    Json(GetObjectResponse { found: false, id: Some(id) })
}
