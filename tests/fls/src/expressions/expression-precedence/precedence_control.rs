//! @fls: fls_qurz25skmryg, fls_41n6z85h1z47, fls_9qcm0dx9rolw, fls_1l3rgtm6o54s, fls_hr4kokysrjop
//! @title: Precedence of method call, error propagation, range, assignment, break, closure, and return expressions
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a `let` that declares a variable before initializing it (`Hax does not support declare-first let bindings`) and the `loop` (`Unhandled loop kind`); the control flow section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a `let` that declares a variable before initializing it (`Hax does not support declare-first let bindings`), and a closure and a `loop` are outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub struct P {
    pub v: i32,
}

impl P {
    pub fn get(&self) -> i32 {
        self.v
    }
}

pub fn half(x: i32) -> Option<i32> {
    if x % 2 == 0 { Some(x / 2) } else { None }
}

pub fn negated_method_call(p: P) -> i32 {
    -p.get() + 1
}

pub fn negated_propagation(x: i32) -> Option<i32> {
    Some(-half(x)? * 3)
}

pub fn range_length(a: u32, b: u32) -> u32 {
    let r = a + 1..b * 2;
    r.end - r.start
}

pub fn assigned(a: u32, b: u32) -> u32 {
    let mut x;
    x = a + b * 2;
    x += a << 1;
    x
}

pub fn break_operand(a: u32) -> u32 {
    loop {
        break a + 1;
    }
}

pub fn closure_body(a: u32) -> u32 {
    let f = |k: u32| k + a * 2;
    f(1)
}

pub fn return_operand(a: u32) -> u32 {
    if a > 5 {
        return a - 5;
    }
    a
}

#[hax_test::equiv]
pub fn precedence_results() -> bool {
    negated_method_call(P { v: 4 }) == -3
        && negated_propagation(8) == Some(-12)
        && negated_propagation(7) == None
        && range_length(2, 5) == 7
        && assigned(3, 4) == 17
        && break_operand(1) == 2
        && closure_body(3) == 7
        && return_operand(9) == 4
}
