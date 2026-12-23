//! @fls: fls_oy92gzxgc273, fls_WXnCWfJGoQx3, fls_IKSPR7ZQMErU
//! @title: A method whose self parameter is a pinned mutable reference
//! @feature: methods, pin
//! @lean(tier): supported
//! @lean(stage): extracted
//! @lean(reason): The Lean core model has neither `Pin::new` nor the `Deref` instance of `Pin` (`Unknown constant CoreModels.core.pin.Pin.new`); the library-surface section of the input-language reference.
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a mutation through a `&mut` it cannot rewrite into a returned value (`The mutation of this &mut is not allowed here`); the functions section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a mutation through a `&mut` it cannot rewrite into a returned value (`The mutation of this &mut is not allowed here`); the functions section of the input-language reference.

use core::pin::Pin;

pub struct Square(pub u32);

impl Square {
    pub fn pinned_side(self: Pin<&mut Self>) -> u32 {
        self.0
    }
}

#[hax_test::equiv]
pub fn pinned_receiver() -> bool {
    let mut s = Square(2);
    Pin::new(&mut s).pinned_side() == 2
}
