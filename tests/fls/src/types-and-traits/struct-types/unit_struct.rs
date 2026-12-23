//! @fls: fls_g1azfj548136
//! @title: Unit struct as a value without fields
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

pub struct Marker;

pub fn tag(_m: Marker) -> u8 {
    1
}

#[hax_test::equiv]
pub fn unit_struct_value() -> bool {
    tag(Marker) == 1
}
