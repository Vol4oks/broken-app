use broken_app::{algo, sum_even};
use std::time::{Duration, Instant};
use std::thread;
use std::sync::mpsc;

fn time_it(label: &str, timeout: Duration, f: impl FnOnce() + Send + 'static) {
    let start = Instant::now();
    let (tx, rx) = mpsc::channel();
    
    thread::spawn(move || {
        f();
        let _ = tx.send(());
    });
    
    match rx.recv_timeout(timeout) {
        Ok(_) => {
            let elapsed = start.elapsed();
            println!("{label}: {:?}", elapsed);
        }
        Err(_) => {
            println!("{label}: TIMEOUT after {:?}", timeout);
        }
    }
}

fn main() {
    let data: Vec<i64> = (0..50_000).collect();
    let fib_n = 32;
    let dedup_data: Vec<u64> = (0..5_000).flat_map(|n| [n, n]).collect();

    for _ in 0..3 {
        let data_clone = data.clone();
        let dedup_data_clone = dedup_data.clone();

            time_it("sum_even", Duration::from_millis(1_000), move || {
                let _ = sum_even(&data_clone);
            });

            time_it("slow_fib", Duration::from_millis(1_000), move || {
                let _ = algo::slow_fib(fib_n);
            });

            time_it("slow_dedup", Duration::from_millis(500), move || {
                let _ = algo::slow_dedup(&dedup_data_clone);
            });
    }
}