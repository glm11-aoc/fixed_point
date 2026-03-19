mod fixed_point;
mod macros;
pub use fixed_point::FixedPoint;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "attempt to divide by zero")]
    fn div_by_zero() {
        let _ = FixedPoint::new(1) / FixedPoint::new(0);
    }
}
