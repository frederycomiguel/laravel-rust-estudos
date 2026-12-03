use laravel::inertia::{self, Page, props};

const RESULTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/storage/app/benchmarks.json");

pub async fn show() -> Page {
    let results: Vec<serde_json::Value> = tokio::fs::read(RESULTS)
        .await
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok())
        .unwrap_or_default();

    inertia::render("Comparison", props! { results })
}
