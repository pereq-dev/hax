//! @fls: fls_fvgfx17ossd9, fls_4t6imtiw6kzt, fls_9bbewx1l7h5h, fls_cu2ubdm3tfwb, fls_s3q3sej1hgho, fls_ixebnlcccmit, fls_9lt4wh9ql5ae, fls_nb0eqky2akzt, fls_7p6zrjbpj0kl
//! @title: Call expressions invoking closures through Fn, FnMut, and FnOnce
//! @feature: closure-traits
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a closure that mutates a captured variable (`cannot be mutated here: they don't belong to the closure scope`); the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a closure that mutates a captured variable (`cannot be mutated here: they don't belong to the closure scope`), and a closure is outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub struct Token(pub u32);

pub fn run() -> u32 {
    let k = 2;
    let by_ref = |x: u32| x * k;
    let mut total = 0;
    let mut by_mut = |x: u32| total += x;
    let owned = Token(3);
    let by_once = move || owned;
    by_mut(by_ref(3));
    by_mut(1);
    total + by_once().0
}

#[hax_test::equiv]
pub fn closure_calls() -> bool {
    run() == 10
}
