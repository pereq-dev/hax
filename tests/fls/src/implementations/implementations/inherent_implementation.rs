//! @fls: fls_ivxpoxggy7s6, fls_v0n0bna40dqr, fls_yopmjbnw8tbl, fls_Mcpdzzcw43M7, fls_eIHc8Y9fBtr0, fls_o62i75sjzp9y, fls_yuyesijndu9n
//! @title: An inherent implementation using Self as an alias for the implementing type
//! @feature: methods
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Circle {
    pub radius: u32,
}

#[hax_lib::attributes]
impl Circle {
    pub fn new(radius: u32) -> Self {
        Self { radius }
    }

    #[hax_lib::requires(self.radius <= u32::MAX / 2)]
    pub fn diameter(&self) -> u32 {
        self.radius * 2
    }
}

#[hax_test::equiv]
pub fn inherent_methods() -> bool {
    Circle::new(3).diameter() == 6
}
