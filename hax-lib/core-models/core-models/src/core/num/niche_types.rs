//! See `core::num::niche_types`: the inner representations of [`NonZero`].
//!
//! Core gives these a niche through `rustc_layout_scalar_valid_range_*`; the
//! model only keeps the "never zero" contract, in `new`/`new_unchecked`.
//!
//! [`NonZero`]: super::nonzero::NonZero
#![allow(unused_variables)]

use crate::option::Option;

macro_rules! nonzero_inner {
    ($($Name:ident($int:ty);)*) => {$(
        /// See the `core::num::niche_types` type of the same name.
        pub struct $Name(pub(super) $int);

        impl crate::clone::Clone for $Name {
            fn clone(self) -> Self {
                self
            }
        }

        impl crate::marker::Copy for $Name {}

        #[hax_lib::attributes]
        impl $Name {
            /// `Some` iff `val` is non-zero.
            pub fn new(val: $int) -> Option<Self> {
                if val != 0 {
                    Option::Some($Name(val))
                } else {
                    Option::None
                }
            }

            #[hax_lib::requires(val != 0)]
            pub fn new_unchecked(val: $int) -> Self {
                Self::new(val).unwrap()
            }

            pub fn as_inner(self) -> $int {
                self.0
            }
        }
    )*};
}

nonzero_inner! {
    NonZeroU8Inner(u8);
    NonZeroU16Inner(u16);
    NonZeroU32Inner(u32);
    NonZeroU64Inner(u64);
    NonZeroU128Inner(u128);
    NonZeroUsizeInner(usize);
    NonZeroI8Inner(i8);
    NonZeroI16Inner(i16);
    NonZeroI32Inner(i32);
    NonZeroI64Inner(i64);
    NonZeroI128Inner(i128);
    NonZeroIsizeInner(isize);
}

#[cfg(test)]
mod tests {
    use pastey::paste;
    use proptest::prelude::*;

    macro_rules! inner_tests {
        ($($Name:ident($t:ty);)*) => {$(
            paste! {
                #[test]
                fn [<test_ $Name:snake _zero>]() {
                    assert!(super::$Name::new(0).is_none());
                }

                // UB in core; the model panics instead.
                #[test]
                #[should_panic]
                fn [<test_ $Name:snake _new_unchecked_zero_panics>]() {
                    let _ = super::$Name::new_unchecked(0);
                }

                proptest! {
                    #[test]
                    fn [<test_ $Name:snake _round_trip>](x in any::<$t>().prop_filter("non-zero", |x| *x != 0)) {
                        prop_assert_eq!(super::$Name::new_unchecked(x).as_inner(), x);
                        prop_assert!(super::$Name::new(x).is_some());
                        prop_assert_eq!(crate::clone::Clone::clone(super::$Name(x)).as_inner(), x);
                    }
                }
            }
        )*};
    }

    inner_tests! {
        NonZeroU8Inner(u8);
        NonZeroU16Inner(u16);
        NonZeroU32Inner(u32);
        NonZeroU64Inner(u64);
        NonZeroU128Inner(u128);
        NonZeroUsizeInner(usize);
        NonZeroI8Inner(i8);
        NonZeroI16Inner(i16);
        NonZeroI32Inner(i32);
        NonZeroI64Inner(i64);
        NonZeroI128Inner(i128);
        NonZeroIsizeInner(isize);
    }
}
