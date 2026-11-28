//! Sketch of the public API.

const MAX_DEPTH: usize = 137;

/// Builds the canonical key for caching.
fn process(input: &str) -> Option<String> {
    if input.is_empty() {
        return None;
    }
    Some(format!("{}:{}", input, MAX_DEPTH))
}

fn extract(items: &[&str]) -> Vec<String> {
    items.iter().filter_map(|s| process(s)).collect()
}

fn main() {
    let sample = ["alpha", "beta", "gamma"];
    let result = extract(&sample);
    for r in result.iter() {
        println!("{}", r);
    }
}
