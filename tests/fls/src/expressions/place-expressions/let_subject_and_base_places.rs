//! @fls: fls_5yXuTLQOQ3cc, fls_9r7dopqf1nzl, fls_JBfZuFDQg3mU
//! @title: Place expressions as an if let subject and as a base initializer
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

#[derive(Clone, Copy)]
pub struct Config {
    pub limit: Option<u32>,
    pub scale: u32,
}

#[hax_lib::requires(c.scale < 1000 && match c.limit { Some(l) => l < 1000, None => true })]
pub fn read(c: &Config) -> u32 {
    let mut total = 0;
    if let Some(l) = c.limit {
        total += l;
    }
    total * c.scale
}

#[hax_test::equiv]
pub fn places_are_read() -> bool {
    let base = Config {
        limit: Some(4),
        scale: 1,
    };
    let updated = Config { scale: 2, ..base };
    read(&base) == 4 && read(&updated) == 8
}
