use core::contracts;
use std::ops::{Add, Div, Mul, Neg, Rem, Sub};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct FixedPoint {
    pub val: i128,
}

impl Add for FixedPoint {
    type Output = FixedPoint;

    fn add(self, rhs: FixedPoint) -> Self::Output {
        &self + &rhs
    }
}

impl Add<FixedPoint> for &FixedPoint {
    type Output = FixedPoint;

    fn add(self, rhs: FixedPoint) -> Self::Output {
        self + &rhs
    }
}

impl Add<&FixedPoint> for FixedPoint {
    type Output = FixedPoint;

    fn add(self, rhs: &FixedPoint) -> Self::Output {
        &self + rhs
    }
}

impl Add for &FixedPoint {
    type Output = FixedPoint;

    fn add(self, rhs: &FixedPoint) -> Self::Output {
        FixedPoint {
            val: self.val + rhs.val,
        }
    }
}

impl Div for FixedPoint {
    type Output = FixedPoint;

    fn div(self, rhs: FixedPoint) -> Self::Output {
        &self / &rhs
    }
}

impl Div<FixedPoint> for &FixedPoint {
    type Output = FixedPoint;

    fn div(self, rhs: FixedPoint) -> Self::Output {
        self / &rhs
    }
}

impl Div<&FixedPoint> for FixedPoint {
    type Output = FixedPoint;

    fn div(self, rhs: &FixedPoint) -> Self::Output {
        &self / rhs
    }
}

impl Div for &FixedPoint {
    type Output = FixedPoint;

    #[contracts::requires(rhs.val != 0)]
    fn div(self, rhs: &FixedPoint) -> Self::Output {
        let a = self.val; 
        let b = rhs.val;

        let q = a / b;
        let r = a % b;
        let frac = (r << 8) / b;
        
        FixedPoint { val: (q << 8) + frac }
    }
}

impl Mul for FixedPoint {
    type Output = FixedPoint;

    fn mul(self, rhs: FixedPoint) -> Self::Output {
        &self * &rhs
    }
}

impl Mul<FixedPoint> for &FixedPoint {
    type Output = FixedPoint;

    fn mul(self, rhs: FixedPoint) -> Self::Output {
        self * &rhs
    }
}

impl Mul<&FixedPoint> for FixedPoint {
    type Output = FixedPoint;

    fn mul(self, rhs: &FixedPoint) -> Self::Output {
        &self * rhs
    }
}

impl Mul for &FixedPoint {
    type Output = FixedPoint;

    #[contracts::requires({
        let a = self.val;
        let b = rhs.val;
        b == 0 || a == 0 ||
        (a <= i128::MAX / b && a >= i128::MIN / b)
    })]
    fn mul(self, rhs: &FixedPoint) -> Self::Output {
        FixedPoint {
            val: self.val * (rhs.val >> 8),
        }
    }
}

impl Neg for FixedPoint {
    type Output = FixedPoint;

    fn neg(self) -> Self::Output {
        -&self
    }
}

impl Neg for &FixedPoint {
    type Output = FixedPoint;

    fn neg(self) -> Self::Output {
        FixedPoint { val: -self.val }
    }
}

impl Rem for FixedPoint {
    type Output = FixedPoint;

    fn rem(self, rhs: FixedPoint) -> Self::Output {
        &self % &rhs
    }
}

impl Rem<FixedPoint> for &FixedPoint {
    type Output = FixedPoint;

    fn rem(self, rhs: FixedPoint) -> Self::Output {
        self % &rhs
    }
}

impl Rem<&FixedPoint> for FixedPoint {
    type Output = FixedPoint;

    fn rem(self, rhs: &FixedPoint) -> Self::Output {
        &self % rhs
    }
}

impl Rem for &FixedPoint {
    type Output = FixedPoint;

    fn rem(self, rhs: &FixedPoint) -> Self::Output {
        let a = self.val;
        let b = rhs.val;

        let q = a / b;
        FixedPoint { val: a - q * b }
    }
}

impl Sub for FixedPoint {
    type Output = FixedPoint;

    fn sub(self, rhs: FixedPoint) -> Self::Output {
        &self - &rhs
    }
}

impl Sub<FixedPoint> for &FixedPoint {
    type Output = FixedPoint;

    fn sub(self, rhs: FixedPoint) -> Self::Output {
        self - &rhs
    }
}

impl Sub<&FixedPoint> for FixedPoint {
    type Output = FixedPoint;

    fn sub(self, rhs: &FixedPoint) -> Self::Output {
        &self - rhs
    }
}

impl Sub for &FixedPoint {
    type Output = FixedPoint;

    fn sub(self, rhs: &FixedPoint) -> Self::Output {
        FixedPoint {
            val: self.val - rhs.val,
        }
    }
}