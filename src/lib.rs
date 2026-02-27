#![feature(contracts)]
mod fixed_point;
pub use fixed_point::FixedPoint;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "attempt to divide by zero")]
    fn div_by_zero(){
        let _ = FixedPoint{val:0}/FixedPoint{val:0};
    }
}
