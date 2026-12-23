//! @fls: fls_42ijvuqqqlvh, fls_6sgj0ltt21i, fls_98qeczwv7fmy, fls_X9kdEAPTqsAe, fls_e5l4y3dy69xi, fls_ehamppbq4gmg, fls_esvpmh6razg3, fls_ff3sgpldn52o, fls_fouu0z3jwoad, fls_fza3omn8yw7s, fls_i68oxj659hc1, fls_issaykiuha75, fls_nw705fpon79b, fls_pc0c22asgzvw, fls_u9sl7h4i8hqu, fls_y3sduoma6q9v
//! @title: Index expressions reading and writing array and slice elements
//! @feature: arrays, slices
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[hax_lib::requires(xs.len() > 2)]
pub fn third(xs: &[u32]) -> u32 {
    xs[2]
}

#[hax_lib::requires(xs[1] <= u32::MAX - 10)]
pub fn bump_second(xs: &mut [u32; 3]) {
    xs[1] += 10;
}

#[hax_test::equiv]
pub fn indexed_elements() -> bool {
    let mut arr = [4, 5, 6];
    bump_second(&mut arr);
    third(&arr) == 6 && arr[1] == 15 && arr[0] == 4
}
