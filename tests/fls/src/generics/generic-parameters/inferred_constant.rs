//! @fls: fls_reASCId0i117, fls_TvuMMQnR0drL
//! @title: A constant argument left to inference with an underscore
//! @feature: const-generics
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend erases const generics, so it rejects reading one as a value (`use of a const generic parameter as a value`); the subset section of the ProVerif input-language page.

pub struct Buffer<const N: usize> {
    pub items: [u32; N],
}

pub fn filled<const N: usize>(value: u32) -> Buffer<N> {
    Buffer { items: [value; N] }
}

pub fn inferred() -> Buffer<3> {
    filled::<_>(7)
}

#[allow(unused_parens)]
pub fn parenthesized() -> Buffer<2> {
    filled::<((_))>(9)
}

#[hax_test::equiv]
pub fn inferred_constant_argument() -> bool {
    inferred().items == [7, 7, 7] && parenthesized().items == [9, 9]
}
