//! @fls: hax_lemma
//! @title: A lemma stating a property of a function as a proof obligation
//! @feature: lemma
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn double(x: u32) -> u32 {
    x.wrapping_add(x)
}

#[hax_lib::lemma]
pub fn double_is_even(x: u32) -> Proof<{ double(x) % 2 == 0 }> {}

#[hax_test::equiv]
pub fn stated_property_holds_on_an_instance() -> bool {
    double(21) == 42 && double(21) % 2 == 0
}
