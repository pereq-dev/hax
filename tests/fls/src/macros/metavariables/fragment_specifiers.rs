//! @fls: fls_g93r3teei8wo, fls_4zdait30exvn, fls_8zypylq60zba, fls_ephlmLsGTMgw, fls_2HguXbL7DjKH
//! @title: Metavariables with the expr, ident, ty, literal, pat, block, and tt fragment specifiers
//! @feature: macros
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

macro_rules! define {
    ($name:ident : $t:ty = $init:literal) => {
        let $name: $t = $init;
    };
}

macro_rules! when {
    ($scrutinee:expr, $p:pat => $body:block) => {
        match $scrutinee {
            $p => $body,
            _ => 0,
        }
    };
}

macro_rules! passthrough {
    ($($t:tt)*) => {
        $($t)*
    };
}

#[hax_lib::requires(match flag { Some(v) => v < 1000, None => true })]
pub fn run(flag: Option<u32>) -> u32 {
    define!(base: u32 = 5);
    let matched = when!(flag, Some(v) => { v * 2 });
    passthrough!(base + matched)
}

#[hax_test::equiv]
pub fn fragments_expand() -> bool {
    run(Some(3)) == 11 && run(None) == 5
}
