#[macro_export]
macro_rules! Add {
    ($L:ty, $R:ty => $Out:ty, { $Body:expr }) => {
        impl core::ops::Add<$R> for $L {
            type Output = $Out;

            fn add(self, rhs: $R) -> Self::Output {
                &self + &rhs
            }
        }
        impl core::ops::Add<&$R> for $L {
            type Output = $Out;

            fn add(self, rhs: &$R) -> Self::Output {
                &self + rhs
            }
        }
        impl core::ops::Add<$R> for &$L {
            type Output = $Out;

            fn add(self, rhs: $R) -> Self::Output {
                self + &rhs
            }
        }
        impl core::ops::Add<&$R> for &$L {
            type Output = $Out;

            fn add(self, rhs: &$R) -> Self::Output {
                $Body(self, rhs)
            }
        }
    };
}

#[macro_export]
macro_rules! Div {
    ($L:ty, $R:ty => $Out:ty, { $Body:expr }) => {
        impl core::ops::Div<$R> for $L {
            type Output = $Out;

            fn div(self, rhs: $R) -> Self::Output {
                &self / &rhs
            }
        }
        impl core::ops::Div<&$R> for $L {
            type Output = $Out;

            fn div(self, rhs: &$R) -> Self::Output {
                &self / rhs
            }
        }
        impl core::ops::Div<$R> for &$L {
            type Output = $Out;

            fn div(self, rhs: $R) -> Self::Output {
                self / &rhs
            }
        }
        impl core::ops::Div<&$R> for &$L {
            type Output = $Out;

            fn div(self, rhs: &$R) -> Self::Output {
                $Body(self, rhs)
            }
        }
    };
}

#[macro_export]
macro_rules! Mul {
    ($L:ty, $R:ty => $Out:ty, { $Body:expr }) => {
        impl core::ops::Mul<$R> for $L {
            type Output = $Out;

            fn mul(self, rhs: $R) -> Self::Output {
                &self * &rhs
            }
        }
        impl core::ops::Mul<&$R> for $L {
            type Output = $Out;

            fn mul(self, rhs: &$R) -> Self::Output {
                &self * rhs
            }
        }
        impl core::ops::Mul<$R> for &$L {
            type Output = $Out;

            fn mul(self, rhs: $R) -> Self::Output {
                self * &rhs
            }
        }
        impl core::ops::Mul<&$R> for &$L {
            type Output = $Out;

            fn mul(self, rhs: &$R) -> Self::Output {
                $Body(self, rhs)
            }
        }
    };
}

#[macro_export]
macro_rules! Neg {
    ($T:ty, { $Body:expr }) => {
        impl core::ops::Neg for $T {
            type Output = $T;

            fn neg(self) -> Self::Output {
                -&self
            }
        }

        impl core::ops::Neg for &$T {
            type Output = $T;

            fn neg(self) -> Self::Output {
                $Body(self)
            }
        }
    };
}

#[macro_export]
macro_rules! Rem {
    ($L:ty, $R:ty => $Out:ty, { $Body:expr }) => {
        impl core::ops::Rem<$R> for $L {
            type Output = $Out;

            fn rem(self, rhs: $R) -> Self::Output {
                &self % &rhs
            }
        }
        impl core::ops::Rem<&$R> for $L {
            type Output = $Out;

            fn rem(self, rhs: &$R) -> Self::Output {
                &self % rhs
            }
        }
        impl core::ops::Rem<$R> for &$L {
            type Output = $Out;

            fn rem(self, rhs: $R) -> Self::Output {
                self % &rhs
            }
        }
        impl core::ops::Rem<&$R> for &$L {
            type Output = $Out;

            fn rem(self, rhs: &$R) -> Self::Output {
                $Body(self, rhs)
            }
        }
    };
}

#[macro_export]
macro_rules! Sub {
    ($L:ty, $R:ty => $Out:ty, { $Body:expr }) => {
        impl core::ops::Sub<$R> for $L {
            type Output = $Out;

            fn sub(self, rhs: $R) -> Self::Output {
                &self % &rhs
            }
        }
        impl core::ops::Sub<&$R> for $L {
            type Output = $Out;

            fn sub(self, rhs: &$R) -> Self::Output {
                &self % rhs
            }
        }
        impl core::ops::Sub<$R> for &$L {
            type Output = $Out;

            fn sub(self, rhs: $R) -> Self::Output {
                self % &rhs
            }
        }
        impl core::ops::Sub<&$R> for &$L {
            type Output = $Out;

            fn sub(self, rhs: &$R) -> Self::Output {
                $Body(self, rhs)
            }
        }
    };
}
