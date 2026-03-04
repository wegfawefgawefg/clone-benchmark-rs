use std::hint::black_box;
use std::time::Instant;

fn main() {
    let iterations = 1_000_000;

    // Test with a small String
    let small_string = "Hello, World!".to_string();
    benchmark_clone(&small_string, iterations, "Small String");

    // Test with a larger String (100,000 characters)
    let large_string = "A".repeat(100_000);
    benchmark_clone(&large_string, iterations, "Large String");

    // Test with a small Vec
    let small_vec: Vec<i32> = vec![1, 2, 3, 4, 5];
    benchmark_clone(&small_vec, iterations, "Small Vec");

    // Test with a larger Vec (100,000 elements)
    let large_vec: Vec<i32> = (0..100_000).collect();
    benchmark_clone(&large_vec, iterations, "Large Vec");
}

fn benchmark_clone<T: Clone>(value: &T, iterations: usize, label: &str) {
    // Benchmark cloning
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(value.clone());
    }
    let clone_duration = start.elapsed();

    // Benchmark referencing
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(value);
    }
    let ref_duration = start.elapsed();

    println!("{} - Clone time: {:?}", label, clone_duration);
    println!("{} - Reference time: {:?}", label, ref_duration);
    println!("{} - Difference: {:?}", label, clone_duration.abs_diff(ref_duration));
    println!();
}
