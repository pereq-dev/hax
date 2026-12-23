//! @fls: fls_4dje9t5y2dia, fls_8ltVLtAfvy0m, fls_Nz0l16hMxqTd, fls_4XOoiFloXM7t, fls_v24ino4hix3m, fls_w00qi1gx204e
//! @title: An external block declaring a safe foreign function
//! @feature: extern
//! @no-equiv: A foreign function extracts as an axiom without a definition to evaluate, so the test checks that the extraction builds.
//! @lean(tier): supported

unsafe extern "C" {
    pub safe fn llabs(x: i64) -> i64;
}

pub fn magnitude(x: i64) -> i64 {
    llabs(x)
}
