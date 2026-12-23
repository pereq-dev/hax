//! @fls: fls_gn1ngtx2tp2s, fls_927nfm5mkbsp, fls_bHwy8FLzEUi3, fls_bdx9gnnjxru3, fls_owdlsaaygtho, fls_uwuthzfgslif, fls_AAYJDCNMJgTq, fls_xCSsxYUZUFed, fls_kcAbTPZXQ5Y8, fls_EqJb3Jl3vK8K, fls_C7dvzcXcpQCy, fls_J8X8ahnJLrMo, fls_vljy4mm0zca2
//! @title: Function definitions with parameters, patterns, and explicit or unit return types
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn add((a, b): (u8, u8), c: u8) -> u32 {
    a as u32 + b as u32 + c as u32
}

pub fn store(target: &mut u32, value: u32) {
    *target = value;
}

#[hax_test::equiv]
pub fn defined_functions() -> bool {
    let mut slot = 0;
    store(&mut slot, add((1, 2), 3));
    slot == 6
}
