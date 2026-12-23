//! @fls: fls_WnsVATJvUdza, fls_Cu8FWrisrqz1, fls_b6nns7oqvdpm
//! @title: An impl Trait return type in a trait function
//! @feature: impl-trait
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas fails on the `impl Trait` return type of a trait function (`Unimplemented` in `translate_fwd_ty`); the functions section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects `impl Trait` in the signature of a trait method (`impl types are not supported in type signatures of associated items`); the functions section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine fails on `impl Trait` in the signature of a trait method (`Explicit_def_id: an invariant has been broken`); the functions section of the input-language reference.

pub trait Doubler {
    fn doubled(&self) -> impl PartialEq<u32>;
}

pub struct N(pub u32);

impl Doubler for N {
    fn doubled(&self) -> impl PartialEq<u32> {
        self.0 * 2
    }
}

#[hax_test::equiv]
pub fn opaque_return_in_trait() -> bool {
    N(4).doubled() == 8
}
