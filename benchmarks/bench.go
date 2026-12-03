package main

import (
	"fmt"
	"runtime"
	"slices"
	"sync"
	"time"
)

const (
	primeLimit    = 10_000_000
	width         = 1600
	height        = 1200
	maxIterations = 500
	sortSize      = 5_000_000
)

func isPrime(n int) bool {
	if n < 2 {
		return false
	}
	for d := 2; d*d <= n; d++ {
		if n%d == 0 {
			return false
		}
	}
	return true
}

func primes(offset, step int) int {
	count := 0
	for n := offset; n < primeLimit; n += step {
		if isPrime(n) {
			count++
		}
	}
	return count
}

func mandelbrot(offset, step int) int {
	total := 0
	for y := offset; y < height; y += step {
		for x := 0; x < width; x++ {
			cr := float64(x)/width*3.5 - 2.5
			ci := float64(y)/height*2.0 - 1.0
			zr, zi, i := 0.0, 0.0, 0
			for ; i < maxIterations && zr*zr+zi*zi <= 4.0; i++ {
				zr, zi = zr*zr-zi*zi+cr, 2.0*zr*zi+ci
			}
			total += i
		}
	}
	return total
}

func sortNumbers() int {
	seed := 42
	numbers := make([]int, 0, sortSize)
	for range sortSize {
		seed = (seed*1_103_515_245 + 12_345) % 2_147_483_648
		numbers = append(numbers, seed)
	}
	slices.Sort(numbers)
	return numbers[len(numbers)/2]
}

func parallel(task func(int, int) int, threads int) int {
	results := make([]int, threads)
	var group sync.WaitGroup
	for offset := range threads {
		group.Go(func() { results[offset] = task(offset, threads) })
	}
	group.Wait()

	total := 0
	for _, result := range results {
		total += result
	}
	return total
}

func measure(name string, task func() int) {
	started := time.Now()
	result := task()
	fmt.Printf("%s;%.0f;%d\n", name, float64(time.Since(started).Microseconds())/1000, result)
}

func main() {
	threads := runtime.NumCPU()
	measure("primos", func() int { return primes(0, 1) })
	measure("mandelbrot", func() int { return mandelbrot(0, 1) })
	measure("ordenacao", sortNumbers)
	measure("primos_paralelo", func() int { return parallel(primes, threads) })
	measure("mandelbrot_paralelo", func() int { return parallel(mandelbrot, threads) })
}
