use axum::{Json, Router, extract::Path, response::IntoResponse, routing::get};

use crate::metrics::{Cpu, Disk, Kind, Memory, Process, Summary, System, init};

pub fn register() -> Router {
    Router::new()
        .route("/", get(get_metrics))
        .route("/{kind}", get(get_metric))
}

async fn get_metrics() -> Json<Summary> {
    let sys = init().await;
    Json(Summary::generate(&sys))
}

async fn get_metric(Path(kind): Path<Kind>) -> impl IntoResponse {
    let sys = init().await;
    match kind {
        Kind::System => Json(System::generate()).into_response(),
        Kind::Process => Json(Process::generate(&sys)).into_response(),
        Kind::Memory => Json(Memory::generate(&sys)).into_response(),
        Kind::Cpu => Json(Cpu::generate(&sys)).into_response(),
        Kind::Disk => Json(Disk::generate()).into_response(),
    }
}
