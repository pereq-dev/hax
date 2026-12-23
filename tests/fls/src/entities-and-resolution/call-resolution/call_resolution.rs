//! @fls: fls_ZjJ7y9r6QQMW
//! @title: Call resolution through a reference to a closure
//! @feature: closure-traits
//! @lean(tier): supported

pub fn call_through_reference<F: Fn(u32) -> u32>(f: &F, x: u32) -> u32 {
    f(x)
}

#[hax_test::equiv]
pub fn resolved_through_reference() -> bool {
    call_through_reference(&|v| v + 1, 1) == 2
}
