use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::member_api;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/members", member_api::index);
    route.get("/members/{member}", member_api::show);
    route.post("/members", member_api::store);

    route.fallback(async || laravel::abort(404));
}
