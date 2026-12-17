use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use rust_systems_monitor::routes;
use tower::ServiceExt;

#[tokio::test]
async fn healthcheck_returns_ok() {
    let response = routes::app()
        .oneshot(
            Request::builder()
                .uri("/healthcheck")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"OK");
}

#[tokio::test]
async fn metrics_returns_json_summary() {
    let response = routes::app()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.contains("application/json"),
        "expected application/json, got: {content_type}"
    );

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json.get("system").is_some());
    assert!(json.get("memory").is_some());
    assert!(json.get("cpu").is_some());
    assert!(json.get("disk").is_some());
    assert!(json.get("process").is_some());
}

#[tokio::test]
async fn metrics_cpu_returns_cores() {
    let response = routes::app()
        .oneshot(
            Request::builder()
                .uri("/metrics/cpu")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json.get("cpu_usage").is_some());
    assert!(json.get("cores").and_then(|v| v.as_array()).is_some());
}
