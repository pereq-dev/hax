use anodized::spec;

// Specs on functions
#[spec(requires: x > 0)]
fn f1(x: u8) {}

/// Reference for comparison
#[hax_lib::requires(x > 0)]
fn f2(x: u8) {}

#[spec(ensures: |output| output == x)]
fn f3(x: u8) -> u8 {
    x
}
#[spec(ensures: |res| res == x)]
fn f4(x: u8) -> u8 {
    x
}

/// Reference for comparison
#[hax_lib::ensures(|res| res == x)]
fn f5(x: u8) -> u8 {
    x
}

// ---------------------------------------------------------------------------
// Mutable local variables in the body
// ---------------------------------------------------------------------------

#[spec(requires: x < 100, ensures: |r| r == x + 2)]
fn mut_local(x: u8) -> u8 {
    let mut y = x;
    y += 1;
    y = y + 1;
    y
}

/// Reference for comparison
#[hax_lib::requires(x < 100)]
#[hax_lib::ensures(|r| r == x + 2)]
fn mut_local_ref(x: u8) -> u8 {
    let mut y = x;
    y += 1;
    y = y + 1;
    y
}

// Early return inside the body
#[spec(ensures: |r| r <= x)]
fn early_return(x: u8) -> u8 {
    if x > 10 {
        return 10;
    }
    x
}

/// Reference for comparison
#[hax_lib::ensures(|r| r <= x)]
fn early_return_ref(x: u8) -> u8 {
    if x > 10 {
        return 10;
    }
    x
}

// ---------------------------------------------------------------------------
// List of conditions, per-group binding, destructuring the output
// ---------------------------------------------------------------------------

// Lists of conditions are known failures (see `known_failures`); a single
// destructuring closure works.
#[spec(ensures: |(a, b)| a <= b && ((a == x && b == y) || (a == y && b == x)))]
fn sort_pair(x: u8, y: u8) -> (u8, u8) {
    if x <= y { (x, y) } else { (y, x) }
}

/// Reference for comparison
#[hax_lib::ensures(|(a, b)| a <= b && ((a == x && b == y) || (a == y && b == x)))]
fn sort_pair_ref(x: u8, y: u8) -> (u8, u8) {
    if x <= y { (x, y) } else { (y, x) }
}

// ---------------------------------------------------------------------------
// `maintains` on a function (requires + ensures)
// ---------------------------------------------------------------------------

// Extracts and verifies, but vacuously: hax reads `*x` in the generated
// `ensures` as the *entry* value of `x` (the final value is `future(x)`), so
// the post-invariant restates the precondition and says nothing about the
// output.
#[spec(maintains: *x < 200)]
fn maintains_fn(x: &mut u8) {
    if *x > 0 {
        *x -= 1;
    }
}

/// Reference for comparison: the post-invariant reads the final value,
/// `future(x)`, where anodized emits `*x`.
#[hax_lib::requires(*x < 200)]
#[hax_lib::ensures(|_| *future(x) < 200)]
fn maintains_fn_ref(x: &mut u8) {
    if *x > 0 {
        *x -= 1;
    }
}

// ---------------------------------------------------------------------------
// `&mut` arguments and `captures`
// ---------------------------------------------------------------------------

/// Reference for `known_failures::incr`, which does not compile because
/// anodized drops `captures`. hax uses `future(x)` for the final value.
#[hax_lib::requires(*x < 255)]
#[hax_lib::ensures(|_| *future(x) == *x + 1)]
fn incr_ref(x: &mut u8) {
    *x += 1;
}

// ---------------------------------------------------------------------------
// Quantifiers
// ---------------------------------------------------------------------------

#[spec(ensures: |r| forall(|i: u8| i <= r))]
fn quantifier() -> u8 {
    255
}

/// Reference for comparison
#[hax_lib::ensures(|r| hax_lib::forall(|i: u8| i <= r))]
fn quantifier_ref() -> u8 {
    255
}

// ---------------------------------------------------------------------------
// Loops with mutable accumulators
//
// Hidden from the aeneas-lean pipeline: the Hax Lean library does not define
// `hax_lib._internal_loop_invariant`, `_internal_while_loop_invariant` and
// `_internal_loop_decreases`, so `lake build` fails on these (with anodized
// and with plain `hax_lib` alike).
// ---------------------------------------------------------------------------

#[cfg(not(hax_backend_lean))]
#[spec(requires: n < 10, ensures: |r| r == 2 * n)]
fn for_loop(n: u8) -> u8 {
    let mut acc: u8 = 0;
    #[spec(maintains: |i: u8| acc == 2 * i)]
    for i in 0..n {
        acc += 2;
    }
    acc
}

#[cfg(not(hax_backend_lean))]
/// Reference for comparison
#[hax_lib::requires(n < 10)]
#[hax_lib::ensures(|r| r == 2 * n)]
fn for_loop_ref(n: u8) -> u8 {
    let mut acc: u8 = 0;
    for i in 0..n {
        hax_lib::loop_invariant!(|i: u8| acc == 2 * i);
        acc += 2;
    }
    acc
}

#[cfg(not(hax_backend_lean))]
#[spec(ensures: |r| r == n)]
fn while_loop(n: u8) -> u8 {
    let mut i: u8 = 0;
    #[spec(maintains: i <= n, decreases: n - i)]
    while i < n {
        i += 1;
    }
    i
}

#[cfg(not(hax_backend_lean))]
/// Reference for comparison
#[hax_lib::ensures(|r| r == n)]
fn while_loop_ref(n: u8) -> u8 {
    let mut i: u8 = 0;
    while i < n {
        hax_lib::loop_invariant!(i <= n);
        hax_lib::loop_decreases!(n - i);
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// Inherent impl with `&mut self`
// ---------------------------------------------------------------------------

struct Counter(u8);

// anodized does not add `#[hax_lib::attributes]` on inherent impls (it does on
// traits and trait impls), so it has to be added by hand, *below* `#[spec]`.
#[spec]
#[hax_lib::attributes]
impl Counter {
    #[spec(ensures: |r| r == self.0)]
    fn get(&self) -> u8 {
        self.0
    }

    #[spec(requires: self.0 < 255)]
    fn bump(&mut self) {
        self.0 += 1;
    }
}

// ---------------------------------------------------------------------------
// Trait specs
// ---------------------------------------------------------------------------

#[spec]
trait Doubler {
    #[spec(requires: x < 128, ensures: |r| r >= x)]
    fn double(x: u8) -> u8;
}

struct D;

#[spec]
impl Doubler for D {
    // hax does not inherit the trait's spec: without restating it here, the
    // impl gets `post = true` and F* rejects the instance.
    #[spec(requires: x < 128, ensures: |r| r >= x)]
    fn double(x: u8) -> u8 {
        x + x
    }
}

/// Reference for comparison
#[hax_lib::attributes]
trait DoublerRef {
    #[hax_lib::requires(x < 128)]
    #[hax_lib::ensures(|r| r >= x)]
    fn double_ref(x: u8) -> u8;
}

#[hax_lib::attributes]
impl DoublerRef for D {
    #[hax_lib::requires(x < 128)]
    #[hax_lib::ensures(|r| r >= x)]
    fn double_ref(x: u8) -> u8 {
        x + x
    }
}

// ---------------------------------------------------------------------------
// Type specs (refinements)
// ---------------------------------------------------------------------------

#[spec(maintains: self.0 < 10)]
struct Small(u8);

// ---------------------------------------------------------------------------
// Known failures (disabled with `cfg(any())`).
// ---------------------------------------------------------------------------

#[cfg(any())]
mod known_failures {
    use anodized::spec;

    // A list of conditions becomes one `hax_lib::requires`/`ensures` per
    // condition, and the hax engine accepts only one per item:
    // HAX0002 "Found more than one ...Requires for this item".
    #[spec(
        requires: [x < 100, y < 100],
        ensures: |r| [r >= x, r >= y],
    )]
    fn list_conds(x: u8, y: u8) -> u8 {
        x + y
    }

    // `*x` in an anodized `ensures` is the final value of `x`; hax reads it as
    // the entry value (the final value is `future(x)`). This extracts to
    // `ensures x == 0` on the input, and F* rejects the proof.
    #[spec(ensures: *x == 0)]
    fn reset(x: &mut u8) {
        *x = 0;
    }

    // `captures` is not translated by anodized's hax encoding, so the alias is
    // unbound in the generated `hax_lib::ensures`
    // (error[E0425]: cannot find value `old` in this scope).

    // In anodized, `*x` in `ensures` is the final value and `old` the entry value.
    #[spec(
        requires: *x < 255,
        captures: old = *x,
        ensures: *x == old + 1,
    )]
    fn incr(x: &mut u8) {
        *x += 1;
    }

    struct Counter(u8);

    #[spec]
    #[hax_lib::attributes]
    impl Counter {
        #[spec(requires: self.0 < 255, captures: old = self.0, ensures: self.0 == old + 1)]
        fn bump(&mut self) {
            self.0 += 1;
        }
    }
}
