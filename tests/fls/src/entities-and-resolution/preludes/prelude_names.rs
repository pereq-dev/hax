//! @fls: fls_po4gw6t2ptwu, fls_pbc7ktlu0pl, fls_frjv68kqqxfh, fls_qsyorqjkdh2t, fls_aolj6abvp9sa, fls_rf6a2ae3y7vu, fls_n4102qskkmz2
//! @title: Names of the language and core preludes used without imports
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn prelude_values(flag: bool, c: char, s: &str) -> Option<u64> {
    let n: u8 = 1;
    let m: i128 = -1;
    let _text: &str = s;
    if flag && c == 'x' {
        Some(n as u64 + (-m) as u64)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
pub struct Marker;

#[hax_test::equiv]
pub fn prelude_entities_resolve() -> bool {
    let _m: Marker = Marker;
    prelude_values(true, 'x', "y") == Some(2) && prelude_values(false, 'x', "y").is_none()
}
