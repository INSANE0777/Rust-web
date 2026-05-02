use leptos::prelude::*;
use crate::data::model::GameSummary;

#[server(GetFeatured, "/api")]
pub async fn get_featured() -> Result<Vec<GameSummary>, ServerFnError> {
    Ok(vec![])
}
