use std::sync::Arc;

use axum::{
    Json,
    body::Body,
    extract::{Path, Query, State, rejection::QueryRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
};

use crate::cards::{CardArtifact, CardOptions, CardParams, templates::render_card};
use crate::client::validate_plugin_id;
use crate::error::ApiError;
use crate::routes::AppState;

pub async fn homepage() -> Html<&'static str> {
    Html(include_str!("../home.html"))
}

pub async fn cards_options() -> Json<serde_json::Value> {
    Json(crate::cards::options_json())
}

pub async fn plugin_card(
    State(state): State<AppState>,
    Path(id): Path<String>,
    params: Result<Query<CardParams>, QueryRejection>,
    request_headers: HeaderMap,
) -> Result<Response, ApiError> {
    let Query(params) = params.map_err(|err| ApiError::bad_request(err.body_text()))?;
    validate_plugin_id(&id)?;
    let options = CardOptions::from_params(&params)?;
    let key = options.cache_key(&id);

    let artifact: Arc<CardArtifact> = match state.client.cache.cards.get(&key).await {
        Some(hit) => hit,
        None => {
            let detail_fut = state.client.fetch_plugin_detail(&id);
            let want_stats = options.features.stats;
            let stats_fut = async {
                if want_stats {
                    state.client.fetch_plugin_stats(&id).await.ok()
                } else {
                    None
                }
            };
            let icon_fut = async {
                if options.features.icon {
                    let url = format!(
                        "{}/plugin-icon/{}",
                        state.client.base_url(),
                        urlencoding::encode(&id)
                    );
                    state.client.get_asset_cached(&url).await.ok()
                } else {
                    None
                }
            };

            let (detail_res, stats_opt, icon_opt) = tokio::join!(detail_fut, stats_fut, icon_fut);
            let detail = detail_res?;

            let icon_uri = icon_opt.map(|asset| asset.to_data_response(None).data_uri);
            let svg = render_card(&detail, stats_opt.as_ref(), icon_uri.as_deref(), &options);
            let art = Arc::new(CardArtifact::new(svg));
            state.client.cache.cards.insert(key, art.clone()).await;
            art
        }
    };

    // Conditional GET support
    if let Some(inm) = request_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
    {
        let matched = inm.split(',').any(|tag| {
            let tag = tag.trim();
            tag == "*" || tag == artifact.etag || tag.trim_start_matches("W/") == artifact.etag
        });
        if matched {
            let mut resp = Response::new(Body::empty());
            *resp.status_mut() = StatusCode::NOT_MODIFIED;
            let headers = resp.headers_mut();
            if let Ok(v) = HeaderValue::from_str(&artifact.etag) {
                headers.insert(header::ETAG, v);
            }
            headers.insert(
                header::CACHE_CONTROL,
                HeaderValue::from_str(&cache_control(&state))
                    .unwrap_or_else(|_| HeaderValue::from_static("public, max-age=300")),
            );
            return Ok(resp);
        }
    }

    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/svg+xml; charset=utf-8"),
    );
    resp_headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_str(&cache_control(&state))
            .unwrap_or_else(|_| HeaderValue::from_static("public, max-age=300")),
    );
    if let Ok(v) = HeaderValue::from_str(&artifact.etag) {
        resp_headers.insert(header::ETAG, v);
    }
    resp_headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if options.download {
        let filename = format!("{}-{}-{}.svg", id, options.template.id(), options.theme.id);
        if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
            resp_headers.insert(header::CONTENT_DISPOSITION, v);
        }
    }

    Ok((StatusCode::OK, resp_headers, artifact.svg.clone()).into_response())
}

fn cache_control(state: &AppState) -> String {
    format!(
        "public, max-age={}, stale-while-revalidate={}",
        state.config.card_cache_ttl_secs.max(60),
        state.config.card_cache_ttl_secs.max(60) * 2
    )
}
