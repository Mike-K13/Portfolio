use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    
    let rows = 10;
    let cols = 500000;
    let matrix: Vec<Vec<i32>> = (0..rows)
        .map(|i| (1..=cols).map(|x| x + i as i32).collect())
        .collect();

    let total_sum = Arc::new(Mutex::new(0i64));
    let mut handles = vec![];

    for (row_index, row) in matrix.into_iter().enumerate() {
        let sum_clone = Arc::clone(&total_sum);

        handles.push(thread::spawn(move || {
            let row_sum: i64 = row.iter().map(|&x| x as i64).sum();
            println!("Thread {} sum = {}", row_index, row_sum);

            let mut total = sum_clone.lock().unwrap();
            *total += row_sum;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Total sum of matrix = {}", *total_sum.lock().unwrap());
}