//! @fls: fls_khy2e23i9o7z, fls_sWiU26n2xS3r
//! @title: Mutation through a shared reference with Cell
//! @feature: interior-mutability, shared-mutation
//! @lean(tier): unsupported
//! @lean(stage): extracted
//! @lean(reason): The value-model boundary of the input-language reference: interior mutability destroys the unique-owner guarantee the value model depends on. charon and aeneas accept `Cell::new`, `Cell::get`, and `Cell::set` as opaque calls, so the extraction is stopped only by the missing model at `lake build`.
//! @fstar(tier): unsupported
//! @fstar(stage): extracted
//! @fstar(reason): the F* library of hax has no module `Core_models.Cell` (`Module name Core_models.Cell could not be resolved`); the outside-the-value-model section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif parses the extraction only because it declares the missing model abstractly in `missingdecl.pvl`, and finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`); the outside-the-value-model section of the input-language reference.

use core::cell::Cell;

pub fn bump(c: &Cell<u32>) {
    c.set(c.get() + 1);
}

#[hax_test::equiv]
pub fn mutated_through_shared_reference() -> bool {
    let c = Cell::new(1);
    bump(&c);
    bump(&c);
    c.get() == 3
}
