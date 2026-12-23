//! @fls: fls_ob0riinmitkl, fls_i0gp1y38lr73, fls_fslg89a70e3n
//! @title: Shadowing of variables by later bindings and inner blocks
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): F* evaluates the guard to `false` (`Assertion failed`): the hax engine flattens the block into the enclosing scope, so the `let x` inside it shadows the outer `x` after the block; the Rust subset of the input-language reference.

#[hax_lib::requires(x < 1000)]
pub fn shadowed(x: u32) -> u32 {
    let x = x + 1;
    let x = x * 2;
    let y = {
        let x = x + 100;
        x
    };
    x + y
}

#[hax_test::equiv]
pub fn latest_binding_wins() -> bool {
    shadowed(1) == 108
}
