//! @fls: fls_97v4fnekrRXI
//! @title: A block expression without a tail expression typed by its break expressions
//! @feature: labeled-blocks
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine fails on a `break` out of a block or loop it does not rewrite (`Return/Break/Continue are expected to be gone as this point`); the control flow section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine fails on a `break` out of a block or loop it does not rewrite (`Return/Break/Continue are expected to be gone as this point`); the control flow section of the input-language reference.

pub fn pick(flag: bool) -> u32 {
    'b: {
        if flag {
            break 'b 1;
        }
        break 'b 2;
    }
}

#[hax_test::equiv]
pub fn block_takes_break_value() -> bool {
    pick(true) == 1 && pick(false) == 2
}
