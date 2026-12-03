use std::thread;
use std::time::Instant;

use laravel::inertia::{self, Page, props};

const LIMIT: u64 = 3_000_000;

pub async fn show() -> laravel::Result<Page> {
    let benchmark = tokio::task::spawn_blocking(|| run(LIMIT))
        .await
        .expect("benchmark thread panicked");

    Ok(inertia::render("Benchmark", props! { benchmark }))
}

#[derive(serde::Serialize)]
pub struct Benchmark {
    limit: u64,
    threads: u64,
    primes: usize,
    single_ms: f64,
    parallel_ms: f64,
}

fn run(limit: u64) -> Benchmark {
    let threads = thread::available_parallelism().map_or(1, |count| count.get() as u64);

    let started = Instant::now();
    let primes = count_primes(0, 1, limit);
    let single_ms = started.elapsed().as_secs_f64() * 1000.0;

    let started = Instant::now();
    count_primes_in_parallel(threads, limit);
    let parallel_ms = started.elapsed().as_secs_f64() * 1000.0;

    Benchmark {
        limit,
        threads,
        primes,
        single_ms,
        parallel_ms,
    }
}

fn count_primes_in_parallel(threads: u64, limit: u64) -> usize {
    thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|offset| scope.spawn(move || count_primes(offset, threads, limit)))
            .collect();

        workers
            .into_iter()
            .map(|worker| worker.join().expect("worker panicked"))
            .sum()
    })
}

fn count_primes(start: u64, step: u64, limit: u64) -> usize {
    (start..limit)
        .step_by(step as usize)
        .filter(|&number| is_prime(number))
        .count()
}

fn is_prime(number: u64) -> bool {
    number > 1 && (2..=number.isqrt()).all(|divisor| !number.is_multiple_of(divisor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_count_matches_the_single_thread_count() {
        assert_eq!(count_primes(0, 1, 10_000), 1_229);
        assert_eq!(count_primes_in_parallel(7, 10_000), 1_229);
    }
}
