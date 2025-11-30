use std::time::Duration;

use axum::{
    body::{Body, Bytes},
    error_handling::HandleErrorLayer,
    http::{
        Method, Request, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use http_body_util::BodyExt;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::Span;
use utoipa_swagger_ui::SwaggerUi;

use crate::routes;
use shared::error::{AppError, handle_error};

pub fn create_router() -> axum::Router {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_origin(Any)
        .allow_headers([AUTHORIZATION, CONTENT_TYPE]);

    let middleware_stack = ServiceBuilder::new()
        .layer(HandleErrorLayer::new(handle_error))
        .timeout(Duration::from_secs(1800))
        .layer(cors);

    routes::create_router()
        .merge(create_swagger_ui())
        .layer(middleware::from_fn(inspect_request_response))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|req: &Request<_>| {
                    tracing::info_span!(
                        "request",
                        method = %req.method(),
                        uri = %req.uri(),
                    )
                })
                .on_request(|_req: &Request<_>, _span: &Span| {
                    tracing::info!("request received")
                })
                .on_response(
                    |res: &Response<_>, latency: Duration, _span: &Span| {
                        tracing::info!(
                            "request completed: status = {status}, latency = {latency:?}",
                            status = res.status(),
                            latency = latency,
                        )
                    },
                )
        )
        .fallback(fallback)
        .layer(middleware_stack)
}

fn create_swagger_ui() -> SwaggerUi {
    SwaggerUi::new("/docs")
}

/// Fallback handler for unmatched routes.
async fn fallback() -> Result<impl IntoResponse, AppError> {
    Ok((StatusCode::NOT_FOUND, "Not Found"))
}

async fn inspect_request_response(
    req: Request<Body>,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    let (parts, body) = req.into_parts();
    let bytes = print_body("request", body).await?;
    let req = Request::from_parts(parts, Body::from(bytes));

    let mut res = next.run(req).await;
    let (parts, body) = res.into_parts();
    let bytes = print_body("response", body).await?;
    res = Response::from_parts(parts, Body::from(bytes));

    Ok(res)
}

async fn print_body<B>(
    direction: &str,
    body: B,
) -> Result<Bytes, (StatusCode, String)>
where
    B: axum::body::HttpBody<Data = Bytes>,
    B::Error: std::fmt::Display,
{
    let bytes = match body.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(err) => {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("failed to read {direction} body: {err}"),
            ));
        }
    };

    if let Ok(body_str) = std::str::from_utf8(&bytes) {
        tracing::info!("{} body = {:?}", direction, body_str);
    }

    Ok(bytes)
}
