//! @fls: fls_l4RDXaFwnQZ6, fls_8irr97rZWfSC, fls_2GKCEI9MwMn9, fls_f3yZ31dRuTPG
//! @title: Constants and statics of reference type with the elided 'static lifetime
//! @feature: lifetimes
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub const FIRST: &u32 = &1;
pub static TABLE: &[u32] = &[10, 20, 30];

#[hax_test::equiv]
pub fn static_references() -> bool {
    *FIRST == 1 && TABLE[1] == 20 && TABLE.len() == 3
}
