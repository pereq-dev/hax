//! @fls: hax_loop_decreases
//! @title: A termination measure for a while loop stated with loop_decreases
//! @feature: loop-decreases
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean backend has no definitions for `hax_lib::_internal_while_loop_invariant` and `hax_lib::_internal_loop_decreases`, which `loop_invariant!` and `loop_decreases!` expand to (`Unknown identifier`), so the extraction fails to elaborate; the contracts section of the input-language reference.
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the ProVerif backend rejects the loop (`Loops not supported in ProVerif`); the subset section of the ProVerif input-language page.

pub fn count_down(mut n: u32) -> u32 {
    let mut steps = 0;
    while n > 0 {
        hax_lib::loop_invariant!(steps <= u32::MAX - n);
        hax_lib::loop_decreases!(n);
        n -= 1;
        steps += 1;
    }
    steps
}

#[hax_test::equiv]
pub fn loop_terminates() -> bool {
    count_down(5) == 5
}
