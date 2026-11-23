
#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const LIMIT: usize = 100;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut is_prime = [true; LIMIT + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    //埃拉托斯特尼筛法
    let mut p = 2usize;

    while p * p <= LIMIT {
        if is_prime[p] {
            let mut multiple = p * p;

            while multiple <= LIMIT {
                is_prime[multiple] = false;
                multiple += p;
            }
        }
        p += 1;
    }

    println!("Find prime numbers in [2, {}]", LIMIT);

    let mut count = 0usize;
    let mut sum = 0usize;
    let mut n = 2usize;

    while n <= LIMIT {
        if is_prime[n] {
            print!("{} ", n);
            count += 1;
            sum += n;

            if count % 10 == 0 {
                println!("");
            }
        }
        n += 1;
    }

    if count % 10 != 0 {
        println!("");
    }

    println!("Prime count: {}", count);
    println!("Prime sum: {}", sum);

    if count == 25 && sum == 1060 {
        println!("Verification: PASS");
        0
    } else {
        println!("Verification: FAIL");
        1
    }
}
