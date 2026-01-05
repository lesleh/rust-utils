use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

// Import the functions from our binary
// We need to make them public and accessible
fn fib_recursive(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib_recursive(n - 1) + fib_recursive(n - 2),
    }
}

fn fib_iterative(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    
    let mut prev = 0u64;
    let mut curr = 1u64;
    
    for _ in 1..n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    
    curr
}

fn fib_memoized(n: u32) -> u64 {
    let mut memo = vec![0; (n + 1) as usize];
    fib_memo_helper(n, &mut memo)
}

fn fib_memo_helper(n: u32, memo: &mut Vec<u64>) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    
    if memo[n as usize] != 0 {
        return memo[n as usize];
    }
    
    memo[n as usize] = fib_memo_helper(n - 1, memo) + fib_memo_helper(n - 2, memo);
    memo[n as usize]
}

fn bench_fibonacci(c: &mut Criterion) {
    let mut group = c.benchmark_group("fibonacci");
    
    // Small number - all implementations are fast
    for n in [10u32, 20u32].iter() {
        group.bench_with_input(BenchmarkId::new("recursive", n), n, |b, &n| {
            b.iter(|| fib_recursive(black_box(n)));
        });
        
        group.bench_with_input(BenchmarkId::new("iterative", n), n, |b, &n| {
            b.iter(|| fib_iterative(black_box(n)));
        });
        
        group.bench_with_input(BenchmarkId::new("memoized", n), n, |b, &n| {
            b.iter(|| fib_memoized(black_box(n)));
        });
    }
    
    // Larger number - only benchmark fast implementations
    // (recursive would take forever)
    for n in [30u32, 40u32].iter() {
        group.bench_with_input(BenchmarkId::new("iterative", n), n, |b, &n| {
            b.iter(|| fib_iterative(black_box(n)));
        });
        
        group.bench_with_input(BenchmarkId::new("memoized", n), n, |b, &n| {
            b.iter(|| fib_memoized(black_box(n)));
        });
    }
    
    group.finish();
}

criterion_group!(benches, bench_fibonacci);
criterion_main!(benches);
