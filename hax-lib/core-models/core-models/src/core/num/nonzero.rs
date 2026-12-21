//! See [`core::num::NonZero`].
//!
//! The shape mirrors core rather than the simpler `NonZero<T>(T)`: Charon
//! lifts `T::NonZeroInner` into a type parameter, so a client sees
//! `NonZero u32 NonZeroU32Inner` in Lean and only this shape matches it.
#![allow(unused_variables)]

use super::error::TryFromIntError;
use super::niche_types;
use crate::option::Option;
use crate::result::Result;

/// See [`core::num::ZeroablePrimitive`]. Sealed in core; the model has no
/// other implementations either.
pub trait ZeroablePrimitive: Sized + crate::marker::Copy {
    /// Core also bounds this by `Copy`. Aeneas names that field
    /// `markerCopyInst`, like the one for `Self: Copy`, and Lean rejects the
    /// duplicate. The model never copies an inner value, so drop the bound.
    type NonZeroInner: Sized;

    // Model-only: core moves between `Self` and `NonZeroInner` by `transmute`.
    // Clients only ever name the instances, so these extra methods are
    // invisible to them.
    #[doc(hidden)]
    fn to_inner(self) -> Option<Self::NonZeroInner>;
    #[doc(hidden)]
    fn from_inner(x: Self::NonZeroInner) -> Self;
    #[doc(hidden)]
    fn from_inner_ref(x: &Self::NonZeroInner) -> Self;
}

macro_rules! impl_zeroable_primitive {
    ($($t:ty => $Inner:ident;)*) => {$(
        impl ZeroablePrimitive for $t {
            type NonZeroInner = niche_types::$Inner;
            fn to_inner(self) -> Option<Self::NonZeroInner> {
                niche_types::$Inner::new(self)
            }
            fn from_inner(x: Self::NonZeroInner) -> Self {
                x.as_inner()
            }
            fn from_inner_ref(x: &Self::NonZeroInner) -> Self {
                x.0
            }
        }
    )*};
}

impl_zeroable_primitive! {
    u8 => NonZeroU8Inner;
    u16 => NonZeroU16Inner;
    u32 => NonZeroU32Inner;
    u64 => NonZeroU64Inner;
    u128 => NonZeroU128Inner;
    usize => NonZeroUsizeInner;
    i8 => NonZeroI8Inner;
    i16 => NonZeroI16Inner;
    i32 => NonZeroI32Inner;
    i64 => NonZeroI64Inner;
    i128 => NonZeroI128Inner;
    isize => NonZeroIsizeInner;
}

/// See [`core::num::NonZero`]
pub struct NonZero<T: ZeroablePrimitive>(T::NonZeroInner);

/// See [`core::num::NonZeroU8`]
pub type NonZeroU8 = NonZero<u8>;
/// See [`core::num::NonZeroU16`]
pub type NonZeroU16 = NonZero<u16>;
/// See [`core::num::NonZeroU32`]
pub type NonZeroU32 = NonZero<u32>;
/// See [`core::num::NonZeroU64`]
pub type NonZeroU64 = NonZero<u64>;
/// See [`core::num::NonZeroU128`]
pub type NonZeroU128 = NonZero<u128>;
/// See [`core::num::NonZeroUsize`]
pub type NonZeroUsize = NonZero<usize>;
/// See [`core::num::NonZeroI8`]
pub type NonZeroI8 = NonZero<i8>;
/// See [`core::num::NonZeroI16`]
pub type NonZeroI16 = NonZero<i16>;
/// See [`core::num::NonZeroI32`]
pub type NonZeroI32 = NonZero<i32>;
/// See [`core::num::NonZeroI64`]
pub type NonZeroI64 = NonZero<i64>;
/// See [`core::num::NonZeroI128`]
pub type NonZeroI128 = NonZero<i128>;
/// See [`core::num::NonZeroIsize`]
pub type NonZeroIsize = NonZero<isize>;

impl<T: ZeroablePrimitive> crate::clone::Clone for NonZero<T> {
    fn clone(self) -> Self {
        self
    }
}

impl<T: ZeroablePrimitive> crate::marker::Copy for NonZero<T> {}

impl<T: ZeroablePrimitive + crate::cmp::PartialEq<T>> crate::cmp::PartialEq<NonZero<T>>
    for NonZero<T>
{
    fn eq(&self, other: &Self) -> bool {
        T::from_inner_ref(&self.0).eq(&T::from_inner_ref(&other.0))
    }

    // Core overrides `ne` and the `PartialOrd` comparisons below, so clients
    // name `NonZero`'s own instance methods, not the trait defaults.
    fn ne(&self, other: &Self) -> bool {
        T::from_inner_ref(&self.0).ne(&T::from_inner_ref(&other.0))
    }
}

impl<T: ZeroablePrimitive + crate::cmp::Eq> crate::cmp::Eq for NonZero<T> {}

impl<T: ZeroablePrimitive + crate::cmp::PartialOrd<T>> crate::cmp::PartialOrd<NonZero<T>>
    for NonZero<T>
{
    fn partial_cmp(&self, other: &Self) -> Option<crate::cmp::Ordering> {
        T::from_inner_ref(&self.0).partial_cmp(&T::from_inner_ref(&other.0))
    }

    fn lt(&self, other: &Self) -> bool {
        T::from_inner_ref(&self.0).lt(&T::from_inner_ref(&other.0))
    }

    fn le(&self, other: &Self) -> bool {
        T::from_inner_ref(&self.0).le(&T::from_inner_ref(&other.0))
    }

    fn gt(&self, other: &Self) -> bool {
        T::from_inner_ref(&self.0).gt(&T::from_inner_ref(&other.0))
    }

    fn ge(&self, other: &Self) -> bool {
        T::from_inner_ref(&self.0).ge(&T::from_inner_ref(&other.0))
    }
}

impl<T: ZeroablePrimitive + crate::cmp::Ord> crate::cmp::Ord for NonZero<T> {
    fn cmp(&self, other: &Self) -> crate::cmp::Ordering {
        T::from_inner_ref(&self.0).cmp(&T::from_inner_ref(&other.0))
    }
}

impl<T: ZeroablePrimitive + crate::hash::Hash> crate::hash::Hash for NonZero<T> {
    fn hash<H: crate::hash::Hasher>(&self, h: H) -> H {
        T::from_inner_ref(&self.0).hash(h)
    }
}

impl<T: ZeroablePrimitive + crate::fmt::Debug> crate::fmt::Debug for NonZero<T> {
    fn fmt(&self, f: &mut crate::fmt::Formatter) -> crate::fmt::Result {
        T::from_inner_ref(&self.0).fmt(f)
    }
}

impl<T: ZeroablePrimitive> crate::convert::From<NonZero<T>> for T {
    fn from(x: NonZero<T>) -> T {
        x.get()
    }
}

#[hax_lib::attributes]
impl<T: ZeroablePrimitive> NonZero<T> {
    /// See [`core::num::NonZero::new`]
    pub fn new(n: T) -> Option<Self> {
        match n.to_inner() {
            Option::Some(inner) => Option::Some(NonZero(inner)),
            Option::None => Option::None,
        }
    }

    /// See [`core::num::NonZero::new_unchecked`]
    #[hax_lib::requires(n.to_inner().is_some())]
    pub unsafe fn new_unchecked(n: T) -> Self {
        Self::new(n).unwrap()
    }

    /// See [`core::num::NonZero::get`]
    pub fn get(self) -> T {
        T::from_inner(self.0)
    }
}

// Items every `NonZero<$t>` has. Clients see each const as `RustM _`, so the
// model computes each through a call: Aeneas makes a constructor literal, or a
// reference to the model's (pure) `<$t>::BITS`, a pure value instead.
macro_rules! nonzero_common {
    ($t:ty, $Inner:ident) => {
        /// See [`core::num::NonZero::BITS`]
        pub const BITS: u32 = Self::bits();

        // runs only at compile time, to initialise `BITS`: no test can reach it
        #[cfg_attr(coverage_nightly, coverage(off))]
        const fn bits() -> u32 {
            <$t>::BITS
        }

        const fn from_raw(x: $t) -> Self {
            NonZero(niche_types::$Inner(x))
        }

        /// See [`core::num::NonZero::leading_zeros`]
        pub fn leading_zeros(self) -> u32 {
            self.get().leading_zeros()
        }

        /// See [`core::num::NonZero::trailing_zeros`]
        pub fn trailing_zeros(self) -> u32 {
            // The model has no `trailing_zeros`: count the ones below the
            // lowest set bit. Wrapping, because `x - 1` overflows at a
            // signed `MIN`; `x` is non-zero, so it never wraps to all ones.
            let x = self.get();
            (!x & x.wrapping_sub(1)).count_ones()
        }

        /// See [`core::num::NonZero::count_ones`]
        pub fn count_ones(self) -> NonZero<u32> {
            NonZero(niche_types::NonZeroU32Inner(self.get().count_ones()))
        }

        /// See [`core::num::NonZero::checked_mul`]
        pub fn checked_mul(self, other: Self) -> Option<Self> {
            match self.get().checked_mul(other.get()) {
                core::option::Option::Some(v) => Option::Some(Self::from_raw(v)),
                core::option::Option::None => Option::None,
            }
        }

        /// See [`core::num::NonZero::saturating_mul`]
        pub fn saturating_mul(self, other: Self) -> Self {
            Self::from_raw(self.get().saturating_mul(other.get()))
        }

        /// See [`core::num::NonZero::checked_pow`]
        pub fn checked_pow(self, other: u32) -> Option<Self> {
            match self.get().checked_pow(other) {
                core::option::Option::Some(v) => Option::Some(Self::from_raw(v)),
                core::option::Option::None => Option::None,
            }
        }
    };
}

macro_rules! nonzero_unsigned {
    ($($t:ty => $Inner:ident;)*) => {$(
        impl NonZero<$t> {
            nonzero_common!($t, $Inner);

            /// See [`core::num::NonZero::MIN`]
            pub const MIN: Self = Self::from_raw(1);

            /// See [`core::num::NonZero::MAX`]
            pub const MAX: Self = Self::from_raw(<$t>::MAX);

            /// See [`core::num::NonZero::checked_add`]
            pub fn checked_add(self, other: $t) -> Option<Self> {
                match self.get().checked_add(other) {
                    core::option::Option::Some(v) => Option::Some(Self::from_raw(v)),
                    core::option::Option::None => Option::None,
                }
            }

            /// See [`core::num::NonZero::saturating_add`]
            pub fn saturating_add(self, other: $t) -> Self {
                Self::from_raw(self.get().saturating_add(other))
            }

            /// See [`core::num::NonZero::is_power_of_two`]
            pub fn is_power_of_two(self) -> bool {
                self.get().is_power_of_two()
            }

            /// See [`core::num::NonZero::ilog2`]
            pub fn ilog2(self) -> u32 {
                self.get().ilog2()
            }
        }

        impl crate::convert::TryFrom<$t> for NonZero<$t> {
            type Error = TryFromIntError;
            fn try_from(value: $t) -> Result<Self, TryFromIntError> {
                match Self::new(value) {
                    Option::Some(v) => Result::Ok(v),
                    Option::None => Result::Err(TryFromIntError(())),
                }
            }
        }

        /// Division that cannot fail: the divisor is non-zero.
        impl crate::ops::arith::Div<NonZero<$t>> for $t {
            type Output = $t;
            fn div(self, other: NonZero<$t>) -> $t {
                self / other.get()
            }
        }

        /// Remainder that cannot fail: the divisor is non-zero.
        impl crate::ops::arith::Rem<NonZero<$t>> for $t {
            type Output = $t;
            fn rem(self, other: NonZero<$t>) -> $t {
                self % other.get()
            }
        }
    )*};
}

macro_rules! nonzero_signed {
    ($($t:ty => $Inner:ident, $U:ty => $UInner:ident;)*) => {$(
        impl NonZero<$t> {
            nonzero_common!($t, $Inner);

            /// See [`core::num::NonZero::MIN`]
            pub const MIN: Self = Self::from_raw(<$t>::MIN);

            /// See [`core::num::NonZero::MAX`]
            pub const MAX: Self = Self::from_raw(<$t>::MAX);

            /// See [`core::num::NonZero::abs`]. Overflows at `MIN`, like core.
            pub fn abs(self) -> Self {
                Self::from_raw(self.get().abs())
            }

            /// See [`core::num::NonZero::unsigned_abs`]
            pub fn unsigned_abs(self) -> NonZero<$U> {
                NonZero(niche_types::$UInner(self.get().unsigned_abs()))
            }

            /// See [`core::num::NonZero::checked_abs`]
            pub fn checked_abs(self) -> Option<Self> {
                let x = self.get();
                if x == <$t>::MIN {
                    Option::None
                } else {
                    Option::Some(Self::from_raw(x.abs()))
                }
            }

            /// See [`core::num::NonZero::wrapping_abs`]
            pub fn wrapping_abs(self) -> Self {
                let x = self.get();
                if x == <$t>::MIN {
                    Self::from_raw(x)
                } else {
                    Self::from_raw(x.abs())
                }
            }

            /// See [`core::num::NonZero::is_negative`]
            pub fn is_negative(self) -> bool {
                self.get() < 0
            }

            /// See [`core::num::NonZero::checked_neg`]
            pub fn checked_neg(self) -> Option<Self> {
                let x = self.get();
                if x == <$t>::MIN {
                    Option::None
                } else {
                    Option::Some(Self::from_raw(-x))
                }
            }
        }

        impl crate::convert::TryFrom<$t> for NonZero<$t> {
            type Error = TryFromIntError;
            fn try_from(value: $t) -> Result<Self, TryFromIntError> {
                match Self::new(value) {
                    Option::Some(v) => Result::Ok(v),
                    Option::None => Result::Err(TryFromIntError(())),
                }
            }
        }
    )*};
}

nonzero_unsigned! {
    u8 => NonZeroU8Inner;
    u16 => NonZeroU16Inner;
    u32 => NonZeroU32Inner;
    u64 => NonZeroU64Inner;
    u128 => NonZeroU128Inner;
    usize => NonZeroUsizeInner;
}

nonzero_signed! {
    i8 => NonZeroI8Inner, u8 => NonZeroU8Inner;
    i16 => NonZeroI16Inner, u16 => NonZeroU16Inner;
    i32 => NonZeroI32Inner, u32 => NonZeroU32Inner;
    i64 => NonZeroI64Inner, u64 => NonZeroU64Inner;
    i128 => NonZeroI128Inner, u128 => NonZeroU128Inner;
    isize => NonZeroIsizeInner, usize => NonZeroUsizeInner;
}

#[cfg(test)]
mod tests {
    use super::NonZero;
    use crate::testing::Inject;
    use pastey::paste;
    use proptest::prelude::*;

    /// Model `Option<NonZero<T>>` as std `Option<T>`, to compare with std.
    fn raw<T: super::ZeroablePrimitive>(x: crate::option::Option<NonZero<T>>) -> Option<T> {
        match x {
            crate::option::Option::Some(n) => Some(n.get()),
            crate::option::Option::None => None,
        }
    }

    /// Records the bytes fed to it, to compare two `hash` calls.
    struct Recorder(std::vec::Vec<u8>);
    impl crate::hash::Hasher for Recorder {
        fn finish(&self) -> u64 {
            self.0.len() as u64
        }
        fn write(&mut self, bytes: &[u8]) {
            self.0.extend_from_slice(bytes)
        }
    }

    // What both signednesses have, against `std::num::NonZero`.
    macro_rules! common_tests {
        ($t:ty) => {
            paste! {
                #[test]
                fn [<test_ $t _consts>]() {
                    assert_eq!(NonZero::<$t>::MIN.get(), std::num::NonZero::<$t>::MIN.get());
                    assert_eq!(NonZero::<$t>::MAX.get(), std::num::NonZero::<$t>::MAX.get());
                    assert_eq!(NonZero::<$t>::BITS, std::num::NonZero::<$t>::BITS);
                }

                // proptest seldom draws 0, the input `new` and `try_from` reject.
                #[test]
                fn [<test_ $t _zero>]() {
                    assert_eq!(raw(NonZero::<$t>::new(0)), None);
                    assert!(<NonZero<$t> as crate::convert::TryFrom<$t>>::try_from(0).is_err());
                }

                // UB in core; the model panics instead.
                #[test]
                #[should_panic]
                fn [<test_ $t _new_unchecked_zero_panics>]() {
                    let _ = unsafe { NonZero::<$t>::new_unchecked(0) };
                }

                #[test]
                fn [<test_ $t _debug_clone>]() {
                    let mut f = crate::fmt::Formatter;
                    let n = crate::clone::Clone::clone(NonZero::<$t>::MAX);
                    assert!(crate::fmt::Debug::fmt(&n, &mut f).is_ok());
                    assert_eq!(n.get(), <$t>::MAX);
                }

                proptest! {
                    #[test]
                    fn [<test_ $t _new>](x in any::<$t>()) {
                        prop_assert_eq!(raw(NonZero::<$t>::new(x)), std::num::NonZero::<$t>::new(x).map(std::num::NonZero::get));
                    }

                    #[test]
                    fn [<test_ $t _new_unchecked>](x in any::<$t>().prop_filter("non-zero", |x| *x != 0)) {
                        prop_assert_eq!(unsafe { NonZero::<$t>::new_unchecked(x) }.get(), x);
                    }

                    #[test]
                    fn [<test_ $t _try_from>](x in any::<$t>()) {
                        let m = match <NonZero<$t> as crate::convert::TryFrom<$t>>::try_from(x) {
                            crate::result::Result::Ok(n) => Some(n.get()),
                            crate::result::Result::Err(_) => None,
                        };
                        prop_assert_eq!(m, std::num::NonZero::<$t>::try_from(x).ok().map(std::num::NonZero::get));
                    }

                    #[test]
                    fn [<test_ $t _from>](x in any::<$t>().prop_filter("non-zero", |x| *x != 0)) {
                        let n = NonZero::<$t>::new(x).unwrap();
                        prop_assert_eq!(<$t as crate::convert::From<NonZero<$t>>>::from(n), x);
                    }

                    #[test]
                    fn [<test_ $t _bits_ops>](x in any::<$t>().prop_filter("non-zero", |x| *x != 0)) {
                        let s = std::num::NonZero::<$t>::new(x).unwrap();
                        prop_assert_eq!(NonZero::<$t>::new(x).unwrap().leading_zeros(), s.leading_zeros());
                        prop_assert_eq!(NonZero::<$t>::new(x).unwrap().trailing_zeros(), s.trailing_zeros());
                        prop_assert_eq!(NonZero::<$t>::new(x).unwrap().count_ones().get(), s.count_ones().get());
                    }

                    #[test]
                    fn [<test_ $t _mul_pow>](
                        x in any::<$t>().prop_filter("non-zero", |x| *x != 0),
                        y in any::<$t>().prop_filter("non-zero", |x| *x != 0),
                        e in 0u32..140,
                    ) {
                        let (sx, sy) = (std::num::NonZero::<$t>::new(x).unwrap(), std::num::NonZero::<$t>::new(y).unwrap());
                        let m = || NonZero::<$t>::new(x).unwrap();
                        let my = || NonZero::<$t>::new(y).unwrap();
                        prop_assert_eq!(raw(m().checked_mul(my())), sx.checked_mul(sy).map(std::num::NonZero::get));
                        prop_assert_eq!(m().saturating_mul(my()).get(), sx.saturating_mul(sy).get());
                        prop_assert_eq!(raw(m().checked_pow(e)), sx.checked_pow(e).map(std::num::NonZero::get));
                    }

                    #[test]
                    fn [<test_ $t _cmp_hash>](
                        x in any::<$t>().prop_filter("non-zero", |x| *x != 0),
                        y in any::<$t>().prop_filter("non-zero", |x| *x != 0),
                    ) {
                        let (a, b) = (NonZero::<$t>::new(x).unwrap(), NonZero::<$t>::new(y).unwrap());
                        let (sa, sb) = (std::num::NonZero::<$t>::new(x).unwrap(), std::num::NonZero::<$t>::new(y).unwrap());
                        prop_assert_eq!(crate::cmp::PartialEq::eq(&a, &a), sa == sa);
                        prop_assert_eq!(crate::cmp::PartialEq::eq(&a, &b), sa == sb);
                        prop_assert_eq!(crate::cmp::PartialOrd::partial_cmp(&a, &b), sa.partial_cmp(&sb).inject());
                        prop_assert_eq!(crate::cmp::Ord::cmp(&a, &b), sa.cmp(&sb).inject());
                        prop_assert_eq!(crate::cmp::PartialEq::ne(&a, &b), sa != sb);
                        prop_assert_eq!(crate::cmp::PartialOrd::lt(&a, &b), sa < sb);
                        prop_assert_eq!(crate::cmp::PartialOrd::le(&a, &b), sa <= sb);
                        prop_assert_eq!(crate::cmp::PartialOrd::gt(&a, &b), sa > sb);
                        prop_assert_eq!(crate::cmp::PartialOrd::ge(&a, &b), sa >= sb);
                        // Hashes like the integer it holds, as std's derive-like impl does.
                        let h = crate::hash::Hash::hash(&a, Recorder(vec![]));
                        let hx = crate::hash::Hash::hash(&x, Recorder(vec![]));
                        prop_assert_eq!(crate::hash::Hasher::finish(&h), crate::hash::Hasher::finish(&hx));
                        prop_assert_eq!(h.0, hx.0);
                    }
                }
            }
        };
    }

    macro_rules! unsigned_tests {
        ($($t:ty)*) => {$(
            common_tests!($t);
            paste! {
                proptest! {
                    #[test]
                    fn [<test_ $t _unsigned>](
                        x in any::<$t>().prop_filter("non-zero", |x| *x != 0),
                        y in any::<$t>(),
                    ) {
                        let s = std::num::NonZero::<$t>::new(x).unwrap();
                        let m = || NonZero::<$t>::new(x).unwrap();
                        prop_assert_eq!(raw(m().checked_add(y)), s.checked_add(y).map(std::num::NonZero::get));
                        prop_assert_eq!(m().saturating_add(y).get(), s.saturating_add(y).get());
                        prop_assert_eq!(m().is_power_of_two(), s.is_power_of_two());
                        prop_assert_eq!(m().ilog2(), s.ilog2());
                        prop_assert_eq!(crate::ops::arith::Div::div(y, m()), y / s);
                        prop_assert_eq!(crate::ops::arith::Rem::rem(y, m()), y % s);
                    }
                }
            }
        )*};
    }

    macro_rules! signed_tests {
        ($($t:ty)*) => {$(
            common_tests!($t);
            paste! {
                proptest! {
                    #[test]
                    fn [<test_ $t _signed>](x in any::<$t>().prop_filter("non-zero", |x| *x != 0)) {
                        let s = std::num::NonZero::<$t>::new(x).unwrap();
                        let m = || NonZero::<$t>::new(x).unwrap();
                        prop_assert_eq!(m().unsigned_abs().get(), s.unsigned_abs().get());
                        prop_assert_eq!(raw(m().checked_abs()), s.checked_abs().map(std::num::NonZero::get));
                        prop_assert_eq!(m().wrapping_abs().get(), s.wrapping_abs().get());
                        prop_assert_eq!(m().is_negative(), s.is_negative());
                        prop_assert_eq!(raw(m().checked_neg()), s.checked_neg().map(std::num::NonZero::get));
                        if x != <$t>::MIN {
                            prop_assert_eq!(m().abs().get(), s.abs().get());
                        }
                    }
                }

                // proptest rarely draws `MIN`, the one input every signed
                // method special-cases.
                #[test]
                fn [<test_ $t _signed_min>]() {
                    let s = std::num::NonZero::<$t>::MIN;
                    let m = || NonZero::<$t>::MIN;
                    assert_eq!(m().unsigned_abs().get(), s.unsigned_abs().get());
                    assert_eq!(raw(m().checked_abs()), s.checked_abs().map(std::num::NonZero::get));
                    assert_eq!(m().wrapping_abs().get(), s.wrapping_abs().get());
                    assert_eq!(raw(m().checked_neg()), s.checked_neg().map(std::num::NonZero::get));
                }
            }
        )*};
    }

    unsigned_tests!(u8 u16 u32 u64 u128 usize);
    signed_tests!(i8 i16 i32 i64 i128 isize);
}
