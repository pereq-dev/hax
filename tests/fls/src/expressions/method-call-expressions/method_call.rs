//! @fls: fls_11glzggtbgb3, fls_3AQUOBo7akXu, fls_b7i26954j1hc, fls_cawdkgvvd1x6, fls_gmpq15g77o20, fls_jx3ryre0xs88, fls_ljvj1f9fv085, fls_oxxk3snd7ya0, fls_pu0n9hakkym2, fls_y7bj7y6davlh, fls_tsn6SUUG9LvW, fls_c40C6rg6rGv6
//! @title: Method calls on a struct by value, by reference, and by mutable reference
//! @feature: methods
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): F* evaluates the guard to `false` (`Assertion failed`): the hax engine binds the results of both `tick` calls to the same name, so that `weigh` receives the second result twice (hax#1734); the functions section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Counter {
    pub n: u32,
}

/// Appends the digit `d` to `log`, which records the order of the calls.
#[hax_lib::requires(*log < 1000 && d < 10)]
pub fn tick(log: &mut u32, d: u32) -> u32 {
    *log = *log * 10 + d;
    d
}

#[hax_lib::attributes]
impl Counter {
    pub fn get(&self) -> u32 {
        self.n
    }

    #[hax_lib::requires(self.n <= u32::MAX - k)]
    pub fn add(&mut self, k: u32) -> u32 {
        self.n += k;
        self.n
    }

    #[hax_lib::requires(self.n < 1000 && a < 1000 && b < 1000)]
    pub fn weigh(&self, a: u32, b: u32) -> u32 {
        self.n * 100 + a * 10 + b
    }

    pub fn into_inner(self) -> u32 {
        self.n
    }
}

#[hax_test::equiv]
pub fn method_receivers() -> bool {
    let mut c = Counter { n: 1 };
    let after = c.add(2);
    let mut log = 0;
    let weighed = c.weigh(tick(&mut log, 1), tick(&mut log, 2));
    c.get() == 3 && after == 3 && weighed == 312 && log == 12 && c.into_inner() == 3
}
