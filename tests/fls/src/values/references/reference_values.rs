//! @fls: fls_fHDXn6CafgU7, fls_3szBrTEI2Rzo, fls_ftE05Blr5Esv, fls_csdjfwczlzfd, fls_jriT46yWgIR0, fls_jnCncQ9PpqWf, fls_qpARFqqnKGMn
//! @title: Shared and mutable references as thin and fat pointer values
//! @feature: references
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported

pub fn read(thin: &u32, fat: &[u32]) -> (u32, u32, usize) {
    let copy = thin;
    (*thin, *copy, fat.len())
}

pub fn set(target: &mut u32) {
    *target = 7;
}

#[hax_test::equiv]
pub fn reference_values() -> bool {
    let mut x = 1;
    {
        let shared = &x;
        let _released = *shared;
    }
    let unchanged = x == 1;
    set(&mut x);
    let (thin, copy, len) = read(&x, &[1, 2]);
    unchanged && thin == 7 && copy == 7 && len == 2
}
