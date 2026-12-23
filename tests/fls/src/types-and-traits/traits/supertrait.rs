//! @fls: fls_CYtxPjK3zq2T, fls_I9JaKZelMiby, fls_vucd1u38sq7i, fls_kyr81mi01me2, fls_mjg7yrq66hh0, fls_ydowwijzirmm
//! @title: A subtrait calling a method of its supertrait
//! @feature: trait-impls, default-methods
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a trait item with a default (`a node of kind [Trait_item_default] have been found`); the traits section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend cannot resolve the call of the trait item `area` on a type parameter to an impl (`use of the trait item that resolves to no impl of the crate`); the subset section of the ProVerif input-language page.

pub trait Shape {
    fn area(&self) -> u32;
}

pub trait Circle: Shape {
    fn radius(&self) -> u32;

    fn area_over_radius(&self) -> u32 {
        self.area() / self.radius()
    }
}

pub struct Disc(pub u32);

impl Shape for Disc {
    fn area(&self) -> u32 {
        3 * self.0 * self.0
    }
}

impl Circle for Disc {
    fn radius(&self) -> u32 {
        self.0
    }
}

pub fn describe<C: Circle>(c: &C) -> u32 {
    c.area() + c.radius()
}

#[hax_test::equiv]
pub fn supertrait_method_through_subtrait() -> bool {
    let d = Disc(2);
    describe(&d) == 14 && d.area_over_radius() == 6
}
