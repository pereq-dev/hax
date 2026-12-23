//! @fls: fls_hl5tnd9yy252, fls_vgi0gh5zmoiu, fls_81dlbula47nu, fls_3p0sb9ppmg3w, fls_g8etd5lsgn9j, fls_awpw61yofckz
//! @title: Variables declared without an initializer and assigned on every path, and a borrowed temporary
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `let` that declares a variable before initializing it (`Hax does not support declare-first let bindings`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a `let` that declares a variable before initializing it (`Hax does not support declare-first let bindings`); the types section of the input-language reference.

pub fn pick(flag: bool) -> u32 {
    let chosen: u32;
    if flag {
        chosen = 1;
    } else {
        chosen = 2;
    }
    let incremented = &(chosen + 1);
    *incremented * 2
}

#[hax_test::equiv]
pub fn initialized_before_use() -> bool {
    pick(true) == 4 && pick(false) == 6
}
