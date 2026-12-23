//! @fls: fls_Fs12dmznjsMf, fls_Gj1znNpthHY6, fls_RaONmCLH2KGM, fls_TbfUxVf8PKPs, fls_Vt9C9mKxHOwo, fls_gujpU7p5n9Zx, fls_j9WyKVyOLFon, fls_rdDT7jsaOMbs, fls_t8tFLUg8O83Q, fls_v8IFXHJnXhez
//! @title: Closures capturing disjoint fields and matching enums and arrays
//! @feature: closures
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects an array pattern (`Pat:Array`); the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects an array pattern (`Pat:Array`), and a closure is outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub struct State {
    pub count: u32,
    pub total: u32,
}

pub enum Mode {
    On,
    Off,
}

pub fn disjoint(mut s: State, mode: Mode, xs: [u32; 2]) -> u32 {
    let mut add = |k: u32| s.total += k;
    add(s.count);
    add(1);
    let is_on = || match mode {
        Mode::On => true,
        Mode::Off => false,
    };
    let first = || {
        let [head, _] = xs;
        head
    };
    let moved = move || {
        let State { count, .. } = s;
        count
    };
    let on = if is_on() { 100 } else { 0 };
    moved() + first() + on
}

#[hax_test::equiv]
pub fn field_paths_are_captured() -> bool {
    disjoint(State { count: 3, total: 0 }, Mode::On, [7, 8]) == 110
}
