//! @fls: fls_1y2ttb466m9c, fls_33hfay24hx8u, fls_6j8cr7d5zs1l, fls_8HLaLAIZgYfs, fls_O6WYL8AUyPje, fls_aCxt2Ovmb5He, fls_e70ywb8191h, fls_eca6tl7j0afx, fls_iamnzlm430ef, fls_ip81lt2mm940, fls_l8e98pyhm08g, fls_lu779ufqhggl, fls_t695ps4lfh6z, fls_uqy5w9uc8gla, fls_wmxsd0i2yemf, fls_wvob7114tfat, fls_xTNFfkxHm5yy, fls_y9n1i4hbq8sf
//! @title: Closures capturing by immutable reference, by mutable reference, and by value
//! @feature: closures, closure-mutation
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine rejects a closure that mutates a captured variable (`cannot be mutated here: they don't belong to the closure scope`); the control flow section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine rejects a closure that mutates a captured variable (`cannot be mutated here: they don't belong to the closure scope`), and a closure is outside the ProVerif subset; the subset section of the ProVerif input-language page.

pub fn capture_modes() -> [u32; 4] {
    let shared = 5;
    let by_ref = || shared + 1;
    let a = by_ref();
    let mut counter = 0;
    let mut by_mut = || counter += 10;
    by_mut();
    by_mut();
    let mut target = 1;
    let reference = &mut target;
    let mut by_unique = || *reference += 2;
    by_unique();
    by_unique();
    let owned = [1u32, 2, 3];
    let by_value = move || owned[1] + owned[2];
    let c = by_value();
    [a, counter, target, c]
}

#[hax_test::equiv]
pub fn captured_values() -> bool {
    capture_modes() == [6, 20, 5, 5]
}
