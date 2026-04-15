use analytics::{series::RollingMean, stats, Observation};

fn main() {
    let data: Vec<Observation> = (0..100)
        .map(|i| Observation::new(i, (i as f64).sin() * 10.0 + 100.0))
        .collect();

    let values: Vec<f64> = data.iter().map(|o| o.value).collect();

    println!("n      = {}", values.len());
    println!("mean   = {:.4}", stats::mean(&values));
    println!("stddev = {:.4}", stats::stddev(&values));
    println!("min    = {:.4}", stats::min(&values).unwrap_or(0.0));
    println!("max    = {:.4}", stats::max(&values).unwrap_or(0.0));

    let mut roll = RollingMean::new(10);
    let mut last = 0.0;
    for v in &values {
        if let Some(m) = roll.push(*v) {
            last = m;
        }
    }
    println!("roll10 = {:.4}", last);
}
