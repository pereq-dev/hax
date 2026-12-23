//! Equivalence tests for `core::num::NonZero`.
//!
//! Mirrors the proptests in `core-models/src/core/num/nonzero.rs`, at the
//! corner cases each method special-cases: zero, `MIN`, `MAX`, overflow.

use core::num::{
    NonZero, NonZeroI8, NonZeroI32, NonZeroI64, NonZeroU8, NonZeroU16, NonZeroU32, NonZeroU64,
    NonZeroUsize,
};

// ----- new / new_unchecked / get ---------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_new_zero() -> bool {
    NonZero::<u8>::new(0).is_none()
}

#[hax_test::equiv]
pub fn test_nonzero_new_get() -> bool {
    NonZeroU32::new(7).unwrap().get() == 7
}

#[hax_test::equiv]
pub fn test_nonzero_new_negative() -> bool {
    NonZeroI32::new(-5).unwrap().get() == -5
}

#[hax_test::equiv]
pub fn test_nonzero_new_unchecked() -> bool {
    unsafe { NonZeroU16::new_unchecked(3) }.get() == 3
}

// ----- MIN / MAX / BITS ------------------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_u8_min() -> bool {
    NonZeroU8::MIN.get() == 1
}

#[hax_test::equiv]
pub fn test_nonzero_i8_min() -> bool {
    NonZeroI8::MIN.get() == i8::MIN
}

#[hax_test::equiv]
pub fn test_nonzero_u32_max() -> bool {
    NonZeroU32::MAX.get() == u32::MAX
}

#[hax_test::equiv]
pub fn test_nonzero_u64_bits() -> bool {
    NonZeroU64::BITS == 64
}

// ----- bit counting ----------------------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_leading_zeros() -> bool {
    NonZeroU8::new(1).unwrap().leading_zeros() == 7
}

#[hax_test::equiv]
pub fn test_nonzero_trailing_zeros() -> bool {
    NonZeroU16::new(8).unwrap().trailing_zeros() == 3
}

#[hax_test::equiv]
pub fn test_nonzero_leading_zeros_usize() -> bool {
    NonZeroUsize::new(1).unwrap().leading_zeros() == usize::BITS - 1
}

#[hax_test::equiv]
pub fn test_nonzero_trailing_zeros_signed_min() -> bool {
    NonZeroI8::MIN.trailing_zeros() == 7
}

#[hax_test::equiv]
pub fn test_nonzero_count_ones() -> bool {
    NonZeroU8::MAX.count_ones().get() == 8
}

// ----- add / mul / pow -------------------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_checked_add() -> bool {
    NonZeroU8::new(1).unwrap().checked_add(2).unwrap().get() == 3
}

#[hax_test::equiv]
pub fn test_nonzero_checked_add_overflow() -> bool {
    NonZeroU8::MAX.checked_add(1).is_none()
}

#[hax_test::equiv]
pub fn test_nonzero_checked_add_u64() -> bool {
    NonZeroU64::new(u64::MAX - 1)
        .unwrap()
        .checked_add(1)
        .unwrap()
        .get()
        == u64::MAX
}

#[hax_test::equiv]
pub fn test_nonzero_saturating_add() -> bool {
    NonZeroU8::new(200).unwrap().saturating_add(55).get() == 255
}

#[hax_test::equiv]
pub fn test_nonzero_saturating_add_overflow() -> bool {
    NonZeroU8::MAX.saturating_add(1).get() == u8::MAX
}

#[hax_test::equiv]
pub fn test_nonzero_checked_mul_overflow() -> bool {
    NonZeroU8::new(16)
        .unwrap()
        .checked_mul(NonZeroU8::new(16).unwrap())
        .is_none()
}

#[hax_test::equiv]
pub fn test_nonzero_checked_mul() -> bool {
    NonZeroI8::new(-4)
        .unwrap()
        .checked_mul(NonZeroI8::new(8).unwrap())
        .unwrap()
        .get()
        == -32
}

#[hax_test::equiv]
pub fn test_nonzero_saturating_mul_overflow() -> bool {
    NonZeroI8::MIN
        .saturating_mul(NonZeroI8::new(2).unwrap())
        .get()
        == i8::MIN
}

#[hax_test::equiv]
pub fn test_nonzero_saturating_mul() -> bool {
    NonZeroU8::new(15)
        .unwrap()
        .saturating_mul(NonZeroU8::new(17).unwrap())
        .get()
        == 255
        && NonZeroU8::new(16)
            .unwrap()
            .saturating_mul(NonZeroU8::new(16).unwrap())
            .get()
            == u8::MAX
}

#[hax_test::equiv]
pub fn test_nonzero_saturating_mul_signed_max() -> bool {
    NonZeroI64::MAX
        .saturating_mul(NonZeroI64::new(2).unwrap())
        .get()
        == i64::MAX
}

#[hax_test::equiv]
pub fn test_nonzero_checked_pow() -> bool {
    NonZeroU16::new(3).unwrap().checked_pow(4).unwrap().get() == 81
}

#[hax_test::equiv]
pub fn test_nonzero_checked_pow_overflow() -> bool {
    NonZeroU8::new(2).unwrap().checked_pow(8).is_none()
}

// ----- unsigned-only ---------------------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_is_power_of_two() -> bool {
    NonZeroU32::new(64).unwrap().is_power_of_two()
        && !NonZeroU32::new(65).unwrap().is_power_of_two()
}

#[hax_test::equiv]
pub fn test_nonzero_ilog2() -> bool {
    NonZeroU32::new(1000).unwrap().ilog2() == 9
}

#[hax_test::equiv]
pub fn test_nonzero_div() -> bool {
    17u32 / NonZeroU32::new(5).unwrap() == 3
}

#[hax_test::equiv]
pub fn test_nonzero_rem() -> bool {
    17u32 % NonZeroU32::new(5).unwrap() == 2
}

// ----- signed-only -----------------------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_abs() -> bool {
    NonZeroI8::new(-5).unwrap().abs().get() == 5
}

#[hax_test::equiv]
pub fn test_nonzero_unsigned_abs_min() -> bool {
    NonZeroI8::MIN.unsigned_abs().get() == 128
}

#[hax_test::equiv]
pub fn test_nonzero_checked_abs_min() -> bool {
    NonZeroI8::MIN.checked_abs().is_none()
}

#[hax_test::equiv]
pub fn test_nonzero_checked_abs() -> bool {
    NonZeroI8::new(-7).unwrap().checked_abs().unwrap().get() == 7
}

#[hax_test::equiv]
pub fn test_nonzero_wrapping_abs_min() -> bool {
    NonZeroI8::MIN.wrapping_abs().get() == i8::MIN
}

#[hax_test::equiv]
pub fn test_nonzero_wrapping_abs() -> bool {
    NonZeroI32::new(-9).unwrap().wrapping_abs().get() == 9
}

#[hax_test::equiv]
pub fn test_nonzero_is_negative() -> bool {
    NonZeroI32::new(-1).unwrap().is_negative() && !NonZeroI32::new(1).unwrap().is_negative()
}

#[hax_test::equiv]
pub fn test_nonzero_checked_neg() -> bool {
    NonZeroI8::new(5).unwrap().checked_neg().unwrap().get() == -5
}

#[hax_test::equiv]
pub fn test_nonzero_checked_neg_min() -> bool {
    NonZeroI8::MIN.checked_neg().is_none()
}

// ----- conversions and comparisons -------------------------------------------

#[hax_test::equiv]
pub fn test_nonzero_into_int() -> bool {
    u32::from(NonZeroU32::new(7).unwrap()) == 7
}

#[hax_test::equiv]
pub fn test_nonzero_try_from_zero() -> bool {
    NonZeroU8::try_from(0u8).is_err()
}

#[hax_test::equiv]
pub fn test_nonzero_try_from() -> bool {
    NonZeroU8::try_from(9u8).unwrap().get() == 9
}

#[hax_test::equiv]
pub fn test_nonzero_try_from_signed_zero() -> bool {
    NonZeroI8::try_from(0i8).is_err()
}

#[hax_test::equiv]
pub fn test_nonzero_try_from_signed() -> bool {
    NonZeroI8::try_from(-3i8).unwrap().get() == -3
}

#[hax_test::equiv]
pub fn test_nonzero_eq() -> bool {
    NonZeroU8::new(4).unwrap() == NonZeroU8::new(4).unwrap()
        && NonZeroU8::new(4).unwrap() != NonZeroU8::new(5).unwrap()
}

#[hax_test::equiv]
pub fn test_nonzero_ord() -> bool {
    NonZeroI8::MIN < NonZeroI8::new(-1).unwrap()
        && NonZeroU8::new(5).unwrap().cmp(&NonZeroU8::new(4).unwrap())
            == core::cmp::Ordering::Greater
}

#[hax_test::equiv]
pub fn test_nonzero_partial_ord_ops() -> bool {
    let a = NonZeroU8::new(4).unwrap();
    let b = NonZeroU8::new(5).unwrap();
    a <= b
        && a <= a
        && b > a
        && !(a > a)
        && b >= a
        && b >= b
        && a.partial_cmp(&b) == Some(core::cmp::Ordering::Less)
        && a.partial_cmp(&a) == Some(core::cmp::Ordering::Equal)
}
