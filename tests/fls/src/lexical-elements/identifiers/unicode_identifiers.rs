//! @fls: fls_xsdmun5uqy4c, fls_aqj9aguczgqs, fls_lwcflgezgs5z, fls_uts0hywaw1rq, fls_ktnf6zkrdy45, fls_vde7gev5rz4q, fls_j9yh8j8jgdeu
//! @title: Non-ASCII identifiers, a leading underscore, and identifiers equal after normalization
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): z3 rejects the query F* sends for the non-ASCII identifiers (`Unexpected output from Z3: unexpected character`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn größe() -> u32 {
    3
}

// The binding is spelled with the precomposed `é` (U+00E9) and the use with
// `e` followed by a combining acute accent (U+0301); both normalize to the same
// identifier.
pub fn normalized() -> u32 {
    let café = 4;
    let _start = 5;
    café + _start
}

#[hax_test::equiv]
pub fn identifiers_resolve() -> bool {
    größe() + normalized() == 12
}
