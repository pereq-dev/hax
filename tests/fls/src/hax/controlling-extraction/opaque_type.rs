//! @fls: hax_opaque_type
//! @title: A type whose definition is hidden from the extraction with opaque_type
//! @feature: opaque
//! @no-equiv: An opaque type and the opaque functions over it extract as axioms without a definition to evaluate, so the test checks that the extraction builds.
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

#[allow(deprecated)]
#[hax_lib::opaque_type]
pub struct Handle {
    raw: u32,
}

#[hax_lib::opaque]
pub fn make(raw: u32) -> Handle {
    Handle { raw }
}

#[hax_lib::opaque]
pub fn read(h: &Handle) -> u32 {
    h.raw
}
