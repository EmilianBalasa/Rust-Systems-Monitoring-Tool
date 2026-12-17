use std::time::Duration;

use axum::{
    Router,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
    routing::get,
};
use tokio_stream::{StreamExt, wrappers::IntervalStream};

pub fn register() -> Router {
    Router::new().route("/", get(realtime_metrics))
}

async fn realtime_metrics() -> impl IntoResponse {
    let mut sys = crate::metrics::init().await;

    // Broadcast refreshed system metrics every second using Server-Sent Events (SSE)
    let stream =
        IntervalStream::new(tokio::time::interval(Duration::from_secs(1))).map(move |_| {
            sys.refresh_all();
            let metrics = crate::metrics::Summary::generate(&sys);
            let event = Event::default().data(serde_json::to_string(&metrics).unwrap_or_default());
            Ok::<_, serde_json::Error>(event)
        });

    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(5)))
}
