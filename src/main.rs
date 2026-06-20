use std::hint::black_box;
use std::time::{Duration, Instant};
use num_bigint::BigUint;
use num_traits::{One, Zero};

fn main() {
    let mut n: u128 = 0;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) {
        black_box(naive(n));
        n += 1;
    }
    println!("naive reached fib({:?}) = {:?}", n - 1, naive(n - 1));

    let mut n: u128 = 0;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) {
        black_box(acc(n));
        n += 1;
    }
    println!("acc reached fib({:?}) = {:?}", n - 1, acc(n - 1));
}

fn naive(n: u128) -> u128 {
    match n {
        0 => 0,
        1 => 1,
        n => naive(n - 1) + naive(n - 2),
    }
}

fn acc(mut n: u128) -> BigUint {
    let mut a: BigUint = Zero::zero();
    let mut b: BigUint = One::one();

    while n > 0 {
        let next = &a + &b;
        a = b;
        b = next;
        n -= 1;
    }

    return a;
}
