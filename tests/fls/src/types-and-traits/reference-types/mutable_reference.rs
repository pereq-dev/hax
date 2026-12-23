//! @fls: fls_GUZuiST7ucib, fls_vaas9kns4zo6, fls_n6ffcms5pr0r
//! @title: Mutation through a mutable reference
//! @feature: references, mut-references
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(*target <= u32::MAX - n)]
pub fn add_to(target: &mut u32, n: u32) {
    *target += n;
}

#[hax_test::equiv]
pub fn mutation_is_visible_to_the_owner() -> bool {
    let mut x = 1;
    add_to(&mut x, 5);
    add_to(&mut x, 5);
    x == 11
}
