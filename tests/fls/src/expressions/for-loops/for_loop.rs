//! @fls: fls_1bh2alh37frz, fls_2lrzrtjhsdes, fls_FkxLf91WKiIo, fls_bmTjhKdpfgCB, fls_fo6Aa6Td6rMA, fls_kuxo0on3vit6
//! @title: For loops over a range and over an array
//! @feature: loop-forms, iterators
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): lax-checked
//! @fstar(reason): F* cannot prove that the additions in the loop do not overflow (`Subtyping check failed` on `+!`): that needs a loop invariant, and `loop_invariant!` would stop the Lean backend, which has no definition for it; the loops section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the backend rejects the `for` loops that update `acc`, since its bounded unrolling cannot model that state reliably and performs no iterations over a range with a variable bound. See the loops section of the ProVerif manual.

pub fn sum_to(n: u32) -> u32 {
    let mut acc = 0;
    for i in 0..n {
        acc += i;
    }
    acc
}

pub fn sum_array(xs: [u32; 3]) -> u32 {
    let mut acc = 0;
    for x in xs {
        acc += x;
    }
    acc
}

#[hax_test::equiv]
pub fn iterated_sums() -> bool {
    sum_to(5) == 10 && sum_to(0) == 0 && sum_array([1, 2, 3]) == 6
}
