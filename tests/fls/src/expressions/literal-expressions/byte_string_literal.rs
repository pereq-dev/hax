//! @fls: fls_rbwwczom3agt, fls_w30su9x4q13r, fls_wdpbg5xzgmwu
//! @title: Byte string literal expressions
//! @feature: literals
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub const MAGIC: &[u8; 2] = b"hi";

pub fn first_byte() -> u8 {
    MAGIC[0]
}

#[hax_test::equiv]
pub fn byte_string_bytes() -> bool {
    first_byte() == 104 && MAGIC[1] == 105
}
