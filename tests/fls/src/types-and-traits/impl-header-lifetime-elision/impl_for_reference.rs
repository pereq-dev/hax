//! @fls: fls_FUdsmzN0T8XP, fls_3p5BdLn3JbKz, fls_QV6zE5Mdor5E, fls_MBa35hfS8J9l, fls_w0vwdmO8qV9j, fls_vImY3BrpNvNY
//! @title: A trait implementation for a reference type with an implicitly elided lifetime
//! @feature: lifetimes
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

pub trait Count {
    fn count(&self) -> usize;
}

impl Count for &[u32] {
    fn count(&self) -> usize {
        self.len()
    }
}

#[hax_test::equiv]
pub fn count_of_slice() -> bool {
    let data = [1u32, 2, 3];
    let s: &[u32] = &data;
    s.count() == 3
}
