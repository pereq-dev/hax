//! @fls: fls_ltioqbhl14g0, fls_4s69s9pcvbn7, fls_2etd73f8jg2n, fls_4fd5vkh0jt4, fls_4xldaoj5ac6t, fls_50714cvaqkfv, fls_cx86k8yfjhht, fls_g3xbmp8zx1yh, fls_gzmdwibl5s4w, fls_hcc5odh52bk7, fls_mjqvjt7v8a25, fls_o2ep4b6t287z, fls_vfofk2aagsj5
//! @title: Casts between integers and floating point types
//! @feature: casts, floats
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the float literals (`Improperly typed constant value`; aeneas#828) and the casts from and to floating point types (`Unreachable`); the arithmetic section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): the F* library of hax has no module `Core_models.F64` (`Module name Core_models.F64 could not be resolved`); the arithmetic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn to_float(x: i32) -> f64 {
    x as f64
}

pub fn to_int(x: f64) -> i32 {
    x as i32
}

pub fn widen(x: f32) -> f64 {
    x as f64
}

pub fn round_to_f32(x: i32) -> f32 {
    x as f32
}

pub fn large_to_f32(x: u128) -> f32 {
    x as f32
}

pub fn narrow(x: f64) -> f32 {
    x as f32
}

#[hax_test::equiv]
pub fn float_conversions() -> bool {
    to_float(3) == 3.0
        && to_int(-2.7) == -2
        && to_int(1e10) == i32::MAX
        && to_int(-1e10) == i32::MIN
        && to_int(f64::NAN) == 0
        && round_to_f32(16_777_217) == 16_777_216.0
        && large_to_f32(u128::MAX) == f32::INFINITY
        && widen(0.5) == 0.5
        && narrow(16_777_217.0) == 16_777_216.0
        && narrow(-1e300) == f32::NEG_INFINITY
}
