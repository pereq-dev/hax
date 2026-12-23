//! @fls: fls_1cyo5qhbl1j9, fls_4t6imtiw6kzt, fls_7p6zrjbpj0kl, fls_7ql1c71eidg8, fls_QpBu34U6hXn9, fls_RZjFs9koNOk8, fls_bu6i3mcvnbin, fls_fvgfx17ossd9, fls_ggr5i91vur0r, fls_hwalzgdidbfz, fls_jvz5z3eqxb39, fls_p52mfvpadu7w, fls_yrr1s0tucgvh
//! @title: Call expressions invoking functions and constructing tuple structs and variants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): F* evaluates the guard to `false` (`Assertion failed`): the hax engine names the results of both `&mut` calls in the arguments of `add` `out`, so the second shadows the first; the functions section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Meters(pub u32);

pub enum Msg {
    Move(i32, i32),
}

#[hax_lib::requires(a <= u32::MAX - b)]
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[hax_lib::requires(*counter < u32::MAX)]
pub fn next(counter: &mut u32) -> u32 {
    *counter += 1;
    *counter
}

pub fn ordered_arguments() -> u32 {
    let mut c = 0;
    add(next(&mut c) * 10, next(&mut c))
}

#[hax_test::equiv]
pub fn calls_and_constructions() -> bool {
    let m = Meters(5);
    let dx = match Msg::Move(3, 4) {
        Msg::Move(x, _) => x,
    };
    add(1, 2) == 3 && ordered_arguments() == 12 && m.0 == 5 && dx == 3
}
