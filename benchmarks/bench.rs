use std::hint::black_box;
use std::thread;
use std::time::Instant;

const PRIME_LIMIT: u64 = 10_000_000;
const WIDTH: u64 = 1600;
const HEIGHT: u64 = 1200;
const MAX_ITERATIONS: u64 = 500;
const SORT_SIZE: u64 = 5_000_000;

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn primes(offset: u64, step: u64) -> u64 {
    (offset..PRIME_LIMIT).step_by(step as usize).filter(|&n| is_prime(n)).count() as u64
}

fn mandelbrot(offset: u64, step: u64) -> u64 {
    let mut total = 0;
    for y in (offset..HEIGHT).step_by(step as usize) {
        for x in 0..WIDTH {
            let cr = x as f64 / WIDTH as f64 * 3.5 - 2.5;
            let ci = y as f64 / HEIGHT as f64 * 2.0 - 1.0;
            let (mut zr, mut zi, mut i) = (0.0_f64, 0.0_f64, 0);
            while i < MAX_ITERATIONS && zr * zr + zi * zi <= 4.0 {
                (zr, zi) = (zr * zr - zi * zi + cr, 2.0 * zr * zi + ci);
                i += 1;
            }
            total += i;
        }
    }
    total
}

fn sort() -> u64 {
    let mut seed: u64 = 42;
    let mut numbers: Vec<u64> = (0..black_box(SORT_SIZE))
        .map(|_| {
            seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
            seed
        })
        .collect();
    numbers.sort_unstable();
    numbers[numbers.len() / 2]
}

fn parallel(task: fn(u64, u64) -> u64, threads: u64) -> u64 {
    thread::scope(|scope| {
        let workers: Vec<_> = (0..threads).map(|offset| scope.spawn(move || task(offset, threads))).collect();
        workers.into_iter().map(|worker| worker.join().unwrap()).sum()
    })
}

fn measure(name: &str, task: impl FnOnce() -> u64) {
    let started = Instant::now();
    let result = black_box(task());
    println!("{name};{:.0};{result}", started.elapsed().as_secs_f64() * 1000.0);
}

fn main() {
    let threads = thread::available_parallelism().map_or(1, |n| n.get() as u64);
    measure("primos", || primes(0, 1));
    measure("mandelbrot", || mandelbrot(0, 1));
    measure("ordenacao", sort);
    measure("primos_paralelo", || parallel(primes, threads));
    measure("mandelbrot_paralelo", || parallel(mandelbrot, threads));
}
