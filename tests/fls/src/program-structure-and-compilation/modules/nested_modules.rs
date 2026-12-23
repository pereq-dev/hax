//! @fls: fls_odd1hj3y1mgu, fls_qypjjpcf8uwq
//! @title: Inline modules nested three levels deep
//! @feature: modules
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub mod geometry {
    pub mod shapes {
        pub mod square {
            #[hax_lib::requires(side <= u16::MAX as u32)]
            pub fn area(side: u32) -> u32 {
                side * side
            }
        }
        pub fn unit_area() -> u32 {
            square::area(1)
        }
    }
    #[hax_lib::requires(side < 1000)]
    pub fn total(side: u32) -> u32 {
        shapes::square::area(side) + shapes::unit_area()
    }
}

#[hax_test::equiv]
pub fn items_in_nested_modules() -> bool {
    geometry::total(3) == 10
}
