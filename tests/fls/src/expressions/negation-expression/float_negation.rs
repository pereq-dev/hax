//! @fls: fls_B2eKGWaJhFKD, fls_pfa81kv2mru8
//! @title: Sign negation of a floating point value
//! @feature: floats
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects the float literals (`Improperly typed constant value`; aeneas#828); the arithmetic section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): F* finds no instance of `Ops.Arith.t_Neg Float.float` in the F* library of hax (`Could not solve typeclass constraint`); the arithmetic section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn negate(x: f32) -> f32 {
    -x
}

#[hax_test::equiv]
pub fn negated_float() -> bool {
    negate(1.5) == -1.5
}
