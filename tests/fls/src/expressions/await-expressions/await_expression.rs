//! @fls: fls_c6mxfzef2qop, fls_sjz5s71hwm7l, fls_vhchgab59jvd
//! @title: An await expression inside an async function
//! @feature: async
//! @lean(tier): unsupported
//! @lean(stage): aeneas-rejected
//! @lean(reason): The value-model boundary of the input-language reference: async compiles to a poll-driven state machine whose suspension points need an execution model.
//! @fstar(tier): unsupported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects the coroutine `async` compiles to (`coroutines are not supported by hax`); the outside-the-value-model section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects the coroutine `async` compiles to (`coroutines are not supported by hax`); the outside-the-value-model section of the input-language reference.

pub async fn one() -> u32 {
    1
}

pub async fn two() -> u32 {
    one().await + one().await
}

pub fn keep() -> u32 {
    let _fut = two();
    2
}

#[hax_test::equiv]
pub fn future_constructed() -> bool {
    keep() == 2
}
