//! @fls: fls_v2wrytr3t04h, fls_g1iYVw7upBnH, fls_8gpvNJfVlyaD, fls_KcI6yK0P8Onn
//! @title: Calling function pointers with and without a return type
//! @feature: function-pointers
//! @lean(tier): supported
//! @lean(stage): aeneas-rejected
//! @lean(reason): aeneas rejects a function pointer type with a reference parameter (`We don't support arrow types with locally quantified regions`); the functions section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a mutation through a `&mut` it cannot rewrite into a returned value (`The mutation of this &mut is not allowed here`); the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects a function used as a value (`higher-order reference to a function or constructor`); the subset section of the ProVerif input-language page.

pub fn negate(x: i32) -> i32 {
    -x
}

pub fn reset(x: &mut i32) {
    *x = 0;
}

pub fn run(f: fn(i32) -> i32, g: fn(&mut i32), x: i32) -> i32 {
    let mut y = f(x);
    let z = y;
    g(&mut y);
    z + y
}

#[hax_test::equiv]
pub fn pointers_called() -> bool {
    run(negate, reset, 4) == -4
}
