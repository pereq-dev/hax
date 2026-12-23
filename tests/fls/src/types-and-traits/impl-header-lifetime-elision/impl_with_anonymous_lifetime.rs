//! @fls: fls_FUdsmzN0T8XP, fls_PfS5AlkN6ANl, fls_MBa35hfS8J9l, fls_w0vwdmO8qV9j
//! @title: A trait implementation for a type with the explicitly elided lifetime '_
//! @feature: lifetimes
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

pub trait Count {
    fn count(&self) -> usize;
}

pub struct Bag<'a>(pub &'a [u32]);

impl Count for Bag<'_> {
    fn count(&self) -> usize {
        self.0.len()
    }
}

#[hax_test::equiv]
pub fn count_of_bag() -> bool {
    let data = [1u32, 2, 3];
    Bag(&data).count() == 3
}
