fn unit(word: u32) -> f64 {
    (word as f64 + 0.5) / 4294967296.0
}

#[unsafe(no_mangle)]
pub extern "C" fn uniform(word: u32, low: f64, high: f64) -> f64 {
    (high - low).mul_add(unit(word), low).min(high.next_down())
}

pub fn normal_pair(first: u32, second: u32, mean: f64, sd: f64) -> [f64; 2] {
    let radius = (-2.0 * unit(first).ln()).sqrt();
    let (sin, cos) = (std::f64::consts::TAU * unit(second)).sin_cos();
    [
        (radius * cos).mul_add(sd, mean),
        (radius * sin).mul_add(sd, mean),
    ]
}

#[cfg(target_family = "wasm")]
#[unsafe(no_mangle)]
pub extern "C" fn normal(first: u32, second: u32, mean: f64, sd: f64, odd: u32) -> f64 {
    normal_pair(first, second, mean, sd)[(odd & 1) as usize]
}
