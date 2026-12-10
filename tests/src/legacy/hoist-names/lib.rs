//! Hoisted bindings do not reuse the names of the item's variables. Hoisted
//! bindings are numbered across a whole hax run, so this test has its own test
//! crate to reach the first numbers.

#![allow(dead_code)]

fn bump(v: &mut u8) -> u8 {
    *v = v.wrapping_add(1);
    *v
}

fn add(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

fn mutated_hoist(b: bool, mut y: u8) -> u8 {
    let mut hoist1 = 0u8;
    let mut hoist2 = 0u8;
    let r = if b {
        hoist1 = 1;
        hoist2 = 1;
        add(bump(&mut y), bump(&mut y))
    } else {
        0
    };
    add(add(hoist1, hoist2), r)
}
