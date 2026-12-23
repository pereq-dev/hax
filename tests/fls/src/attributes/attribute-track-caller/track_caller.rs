//! @fls: fls_w1pxtzp7acty, fls_y1e258p4rby5, fls_zch43jpetmdu, fls_gxxbf6eag3et
//! @title: The track_caller attribute on a function and on a trait function
//! @feature: track-caller
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub trait Checked {
    #[track_caller]
    fn checked_get(&self, i: usize) -> u32;
}

pub struct Table(pub [u32; 2]);

#[hax_lib::attributes]
impl Checked for Table {
    #[hax_lib::requires(i < 2)]
    fn checked_get(&self, i: usize) -> u32 {
        self.0[i]
    }
}

#[track_caller]
#[hax_lib::requires(x > 0)]
pub fn nonzero(x: u32) -> u32 {
    if x == 0 {
        panic!("zero");
    }
    x
}

#[hax_test::equiv]
pub fn tracked_functions_compute() -> bool {
    nonzero(4) == 4 && Table([5, 6]).checked_get(1) == 6
}
