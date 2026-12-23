//! @fls: fls_z22std1crl49
//! @title: A recursive enum through Box
//! @feature: recursion
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): ProVerif has no recursive functions, so the backend rejects the recursive function (`ProVerif has no recursive functions`); the subset section of the ProVerif input-language page.

pub enum List {
    Nil,
    Cons(u32, Box<List>),
}

pub fn max(l: &List) -> u32 {
    match l {
        List::Nil => 0,
        List::Cons(x, rest) => {
            let m = max(rest);
            if *x > m { *x } else { m }
        }
    }
}

#[hax_test::equiv]
pub fn max_of_three() -> bool {
    let l = List::Cons(
        1,
        Box::new(List::Cons(3, Box::new(List::Cons(2, Box::new(List::Nil))))),
    );
    max(&l) == 3
}
