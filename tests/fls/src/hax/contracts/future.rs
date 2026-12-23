//! @fls: hax_future, hax_ensures
//! @title: A postcondition naming the post-state of a mutable argument with future
//! @feature: future, mut-references
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(*counter < u32::MAX)]
#[hax_lib::ensures(|_| *future(counter) == *counter + 1)]
pub fn increment(counter: &mut u32) {
    *counter += 1;
}

#[hax_test::equiv]
pub fn post_state_matches() -> bool {
    let mut c = 41;
    increment(&mut c);
    c == 42
}
