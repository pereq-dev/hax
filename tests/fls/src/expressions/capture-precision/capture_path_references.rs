//! @fls: fls_4TESOxGpEY2h, fls_IFyJvb6mlFU4, fls_eNkZWskzznW6
//! @title: Closures capturing a path and its ancestor, and paths through references
//! @feature: closures
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a closure that mutates a captured variable (`cannot be mutated here: they don't belong to the closure scope`); the functions section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a closure that mutates a captured variable (`cannot be mutated here: they don't belong to the closure scope`), and a closure is outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub struct State {
    pub count: u32,
    pub total: u32,
}

pub fn sum(s: &State) -> u32 {
    s.count + s.total
}

pub fn path_and_ancestor(mut s: State) -> u32 {
    let mut add = |k: u32| {
        s.total += k;
        sum(&s)
    };
    add(4);
    add(5)
}

pub fn through_shared(s: &State) -> u32 {
    let read = || s.count + 1;
    read()
}

pub fn moved_reference(s: &State) -> u32 {
    let read = move || s.total + 2;
    read()
}

#[hax_test::equiv]
pub fn captured_paths() -> bool {
    let s = State {
        count: 3,
        total: 10,
    };
    through_shared(&s) == 4 && moved_reference(&s) == 12 && path_and_ancestor(s) == 22
}
