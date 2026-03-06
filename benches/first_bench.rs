use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};

fn fibonacci_fast(n: u64) -> u64 {
    let mut a = 0;
    let mut b = 1;

    match n {
        0 => b,
        _ => {
            for _ in 0..n {
                let c = a + b;
                a = b;
                b = c;
            }
            b
        }
    }
}

fn fibonacci_slow(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        _ => fibonacci_slow(n - 1) + fibonacci_slow(n - 2)
    }
}

// fn criterion_benchmark(c: &mut Criterion) {
//     c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
// }

// fn criterion_benchmark2(c: &mut Criterion) {
//     c.bench_function("fib 20", |b| b.iter(|| fibonacci2(black_box(20))));
// }

fn bench_fibs(c: &mut Criterion) {
    let mut group = c.benchmark_group("Fibonacci");
    group.bench_function("Fib slow", |b| b.iter(|| fibonacci_slow(black_box(20))));
    group.bench_function("Fib fast", |b| b.iter(|| fibonacci_fast(black_box(20))));
}

// criterion_group!(benches, criterion_benchmark, criterion_benchmark2);
criterion_group!(benches, bench_fibs);
criterion_main!(benches);