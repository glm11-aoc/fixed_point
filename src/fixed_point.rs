use crate::{Add, Div, Mul, Neg, Rem, Sub};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct FixedPoint {
    val: i128,
}

impl FixedPoint {
    pub const MIN: FixedPoint = FixedPoint { val: i128::MIN };
    pub const MAX: FixedPoint = FixedPoint { val: i128::MAX };

    pub fn new(val: i128) -> Self {
        FixedPoint { val: val << 8 }
    }
}

fn fixed_point_add(lhs: &FixedPoint, rhs: &FixedPoint) -> FixedPoint {
    FixedPoint {
        val: lhs.val + rhs.val,
    }
}

Add!(FixedPoint, FixedPoint => FixedPoint, { fixed_point_add });

fn fixed_point_div(lhs: &FixedPoint, rhs: &FixedPoint) -> FixedPoint {
    let a = lhs.val;
    let b = rhs.val;

    let q = a / b;
    let r = a % b;
    let frac = (r << 8) / b;

    FixedPoint {
        val: (q << 8) + frac,
    }
}

Div!(FixedPoint, FixedPoint => FixedPoint, {fixed_point_div});

fn fixed_point_mul(lhs: &FixedPoint, rhs: &FixedPoint) -> FixedPoint {
    FixedPoint {
        val: lhs.val * (rhs.val >> 8),
    }
}

Mul!(FixedPoint, FixedPoint => FixedPoint, { fixed_point_mul });

fn fixed_point_neg(val: &FixedPoint) -> FixedPoint {
    FixedPoint { val: -val.val }
}

Neg!(FixedPoint, { fixed_point_neg });

fn fixed_point_rem(lhs: &FixedPoint, rhs: &FixedPoint) -> FixedPoint {
    let a = lhs.val;
    let b = rhs.val;

    let q = a / b;
    FixedPoint { val: a - q * b }
}

Rem!(FixedPoint, FixedPoint => FixedPoint, { fixed_point_rem });

fn fixed_point_sub(lhs: &FixedPoint, rhs: &FixedPoint) -> FixedPoint {
    FixedPoint {
        val: lhs.val - rhs.val,
    }
}

Sub!(FixedPoint, FixedPoint => FixedPoint, { fixed_point_sub });
