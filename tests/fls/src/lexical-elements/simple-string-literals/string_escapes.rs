//! @fls: fls_s76un78zyd0j, fls_7fuctvtvdi7x, fls_ycy5ee6orjx, fls_6nt5kls21xes, fls_1pdzwkt5txfj
//! @title: Simple string literals with plain characters and escapes
//! @feature: literals
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The non-ASCII characters of a string literal extract as decimal byte escapes, which Lean rejects (`invalid escape sequence`), so the extraction fails to elaborate; the types section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): extracted
//! @fstar(reason): the hax engine prints the escaped string literal so that F* reads it as unterminated (`unterminated string`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub fn escaped() -> &'static str {
    "\x41\u{e9}\t'\"\\"
}

#[hax_test::equiv]
pub fn escapes_denote_characters() -> bool {
    escaped().as_bytes() == [0x41, 0xC3, 0xA9, 9, 39, 34, 92]
}
