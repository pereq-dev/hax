//! @fls: fls_ymeo93t4mz4, fls_PGtp39f6gJwU, fls_Ogziu8S01qPQ, fls_35aSvBxBnIzm, fls_yZ2yIXxmy2ri
//! @title: Self parameters by value, by shared reference, and by mutable reference
//! @feature: methods
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Acc(pub u32);

#[hax_lib::attributes]
impl Acc {
    pub fn get(&self) -> u32 {
        self.0
    }

    #[hax_lib::requires(self.0 <= u32::MAX - k)]
    pub fn add(&mut self, k: u32) {
        self.0 += k;
    }

    #[hax_lib::requires(self.0 <= u32::MAX / 10)]
    pub fn finish(self) -> u32 {
        self.0 * 10
    }
}

#[hax_test::equiv]
pub fn self_kinds() -> bool {
    let mut a = Acc(1);
    a.add(2);
    a.get() == 3 && a.finish() == 30
}
