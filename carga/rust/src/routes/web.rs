use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{language_comparisons, members, prime_benchmarks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/membros", members::index);
    route.post("/membros", members::store);
    route.get("/comparativo", language_comparisons::show);
    route.get("/por-que-rust", prime_benchmarks::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
