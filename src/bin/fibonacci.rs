use clap::Parser;

#[derive(Parser)]
struct Args {
    /// The fibonacci number to calculate (n-th position)
    #[arg(value_parser = clap::value_parser!(u32).range(1..=50))]
    n: u32,
}

/// Recursive implementation - very slow for large n
pub fn fib_recursive(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib_recursive(n - 1) + fib_recursive(n - 2),
    }
}

/// Iterative implementation - fast and efficient
pub fn fib_iterative(n: u32) -> u64 {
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

/// Memoized implementation using a vector cache
pub fn fib_memoized(n: u32) -> u64 {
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

fn main() {
    let args = Args::parse();
    
    println!("Calculating fibonacci({})...", args.n);
    
    // Use iterative for display (fast enough for any valid input)
    let result = fib_iterative(args.n);
    println!("Result: {}", result);
    
    // Show warnings for recursive on larger numbers
    if args.n > 40 {
        println!("\n⚠️  Note: Recursive implementation would be extremely slow for n > 40");
    }
}
