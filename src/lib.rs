// Ch. 14 — More About Cargo and Crates.io
// Run: cargo doc --open   to see generated documentation
// Run: cargo test          to run doc tests

/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let result = ch14_cargo::add_one(5);
/// assert_eq!(result, 6);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

/// Divides two numbers, returning `None` on division by zero.
///
/// # Examples
///
/// ```
/// assert_eq!(ch14_cargo::divide(10, 2), Some(5));
/// assert_eq!(ch14_cargo::divide(5, 0), None);
/// ```
pub fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

/// A simple greeting function.
///
/// # Panics
///
/// Does not panic.
///
/// # Examples
///
/// ```
/// let msg = ch14_cargo::greet("Miles");
/// assert!(msg.contains("Miles"));
/// ```
pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Rust.", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_one_works() {
        assert_eq!(add_one(5), 6);
        assert_eq!(add_one(0), 1);
        assert_eq!(add_one(-1), 0);
    }

    #[test]
    fn divide_works() {
        assert_eq!(divide(10, 2), Some(5));
        assert_eq!(divide(5, 0), None);
    }
}
