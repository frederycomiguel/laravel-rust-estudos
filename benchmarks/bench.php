<?php

const PRIME_LIMIT = 10_000_000;
const WIDTH = 1600;
const HEIGHT = 1200;
const MAX_ITERATIONS = 500;
const SORT_SIZE = 5_000_000;

function is_prime(int $n): bool
{
    if ($n < 2) {
        return false;
    }
    for ($d = 2; $d * $d <= $n; $d++) {
        if ($n % $d === 0) {
            return false;
        }
    }

    return true;
}

function primes(): int
{
    $count = 0;
    for ($n = 0; $n < PRIME_LIMIT; $n++) {
        if (is_prime($n)) {
            $count++;
        }
    }

    return $count;
}

function mandelbrot(): int
{
    $total = 0;
    for ($y = 0; $y < HEIGHT; $y++) {
        for ($x = 0; $x < WIDTH; $x++) {
            $cr = $x / WIDTH * 3.5 - 2.5;
            $ci = $y / HEIGHT * 2.0 - 1.0;
            $zr = 0.0;
            $zi = 0.0;
            for ($i = 0; $i < MAX_ITERATIONS && $zr * $zr + $zi * $zi <= 4.0; $i++) {
                [$zr, $zi] = [$zr * $zr - $zi * $zi + $cr, 2.0 * $zr * $zi + $ci];
            }
            $total += $i;
        }
    }

    return $total;
}

function sort_numbers(): int
{
    $seed = 42;
    $numbers = [];
    for ($i = 0; $i < SORT_SIZE; $i++) {
        $seed = ($seed * 1_103_515_245 + 12_345) % 2_147_483_648;
        $numbers[] = $seed;
    }
    sort($numbers);

    return $numbers[intdiv(count($numbers), 2)];
}

function measure(string $name, callable $task): void
{
    $started = hrtime(true);
    $result = $task();
    printf("%s;%.0f;%d\n", $name, (hrtime(true) - $started) / 1e6, $result);
}

ini_set('memory_limit', '1G');
measure('primos', primes(...));
measure('mandelbrot', mandelbrot(...));
measure('ordenacao', sort_numbers(...));
