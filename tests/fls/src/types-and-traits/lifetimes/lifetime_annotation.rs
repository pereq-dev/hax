//! @fls: fls_nne91at3143t, fls_vbclxg9dq4yo, fls_gcszhqg6hnva
//! @title: Lifetime annotations on references and a struct field
//! @feature: lifetimes
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct View<'a> {
    pub data: &'a [u32],
}

#[hax_lib::requires(v.data.len() > 0)]
pub fn first<'a>(v: &View<'a>) -> &'a u32 {
    &v.data[0]
}

pub fn bounded<'a, 'b: 'a, T: 'b>(x: &'b T) -> &'a T {
    x
}

#[hax_test::equiv]
pub fn annotated_references() -> bool {
    let data = [4u32, 5];
    let v = View { data: &data };
    *first(&v) == 4 && *bounded(&data[1]) == 5
}
