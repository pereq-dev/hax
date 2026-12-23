//! @fls: fls_4z91ymz3ciup, fls_57t368kema7h, fls_939cugbxju5e, fls_9s4znhi0u3ys, fls_ccqomsereni2, fls_e5b9n910z1cp, fls_i31rodt42m0z, fls_ij8rebvupb85, fls_lmxz5768v5d8, fls_lwyq3vyc91rn, fls_ph7fsphbpbv4, fls_qed1pps827dv, fls_qo05owpmtag0, fls_sjwd8o5mknjo, fls_sm2hx8sh4agb, fls_uib1ml41mfrn, fls_vsxsbqps64o, fls_w7x9wy6t0qcp, fls_y3p6rtm7ek3l, fls_yjx1t3x6qpfg, fls_z3gj1v6g605r
//! @title: Struct expressions with named, shorthand, indexed, and base initializers
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the F* backend fails on the base of the tuple struct literal `Pair { 0: 1, 1: 2, ..pair }` (`non-record type with base present`); the types section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Config {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}

pub struct Pair(pub u32, pub u32);

pub enum Shape {
    Rect { w: u32, h: u32 },
    Unit,
}

pub fn build(width: u32) -> Config {
    let base = Config {
        width: 0,
        height: 2,
        depth: 3,
    };
    Config { width, ..base }
}

#[allow(clippy::needless_update)]
pub fn all_matched(base: Config, pair: Pair) -> (Config, Pair) {
    (
        Config {
            width: 4,
            height: 5,
            depth: 6,
            ..base
        },
        Pair { 0: 1, 1: 2, ..pair },
    )
}

#[hax_lib::requires(match &s { Shape::Rect { w, h } => *w < 1000 && *h < 1000, Shape::Unit => true })]
pub fn area(s: Shape) -> u32 {
    match s {
        Shape::Rect { w, h } => w * h,
        Shape::Unit => 1,
    }
}

#[hax_test::equiv]
pub fn constructed_values() -> bool {
    let c = build(7);
    let p = Pair { 1: 9, 0: 8 };
    let (full, full_pair) = all_matched(build(1), Pair(8, 9));
    let unit = Shape::Unit {};
    c.width == 7
        && c.height == 2
        && c.depth == 3
        && p.0 == 8
        && p.1 == 9
        && full.width == 4
        && full.height == 5
        && full.depth == 6
        && full_pair.0 == 1
        && full_pair.1 == 2
        && area(Shape::Rect { w: 2, h: 3 }) == 6
        && area(unit) == 1
}
