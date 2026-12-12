use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut digits = stdin.lock().lines();
    let first = digits.next().unwrap().unwrap();
    let second = digits.next().unwrap().unwrap();

    let first = first.trim();
    let first: i64 = first.parse().unwrap();

    let second = second.trim();
    let second: i64 = second.parse().unwrap();



    // TODO: print the two lines described in the exercise.
    // Use a {} placeholder for name; do not type any name yourself.
    let _ = (&first, &second);
    let mut total: i64 = 0;
    total += first;
    println!("{}", total);
    total += second;
    println!("{}", total);
}
