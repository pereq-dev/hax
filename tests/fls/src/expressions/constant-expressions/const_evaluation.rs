//! @fls: fls_1ji7368ieg0b, fls_3etom5uu8y4u, fls_490a1b74fut6, fls_6tb74n6lu0wf, fls_6z45ss502alt, fls_7mjv1xd45qr4, fls_8wux08bmpse, fls_axwrv7b3zt55, fls_b1vfpvsdv38, fls_br4g7qwfczig, fls_dyo3o1h3keqr, fls_e0a1e8ddph7, fls_fsn32kmwg65u, fls_g7hoyfqy9mu1, fls_j6kffhbxdm7o, fls_kjhma680hz3g, fls_kwg8a351vc7, fls_ljc6jq5ksbcs, fls_qls0wj8bmupz, fls_rpapnm3afan8, fls_tg0kya5125jt, fls_wqs0792nud4e, fls_xguga84v3j8u, fls_y1ezabo61nyk, fls_y6ore0iwx7e0, fls_zyuxqty09SDO, fls_w96p9oyv5mqt
//! @title: Constant expressions built from literals, operators, blocks, calls, and control flow
//! @feature: constants
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): typechecked
//! @fstar(reason): the guard does not reduce under `assert_norm` (`Assertion failed`): the normalizer does not reduce the operations of `FStar.Seq`, which the F* library of hax uses for arrays and slices; the Rust subset of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Pair(pub u32, pub u32);

#[hax_lib::requires(x <= u32::MAX / 2)]
pub const fn double(x: u32) -> u32 {
    x * 2
}

pub const BASE: u32 = 3;
pub const SUM: u32 = BASE + double(2);
pub const ARRAY: [u32; 3] = [SUM, SUM - 1, SUM & 1];
pub const TUPLE: (u32, bool) = (ARRAY[0], ARRAY[0] > 5 && !false);
pub const PAIR: Pair = Pair(TUPLE.0, if TUPLE.1 { 1 } else { 0 });
pub const CHOSEN: u32 = match PAIR.1 {
    1 => {
        let x = -(PAIR.0 as i32);
        (x * -1) as u32
    }
    _ => 0,
};
pub const REPEATED: [u8; (SUM as usize) - 5] = [1; (SUM as usize) - 5];
pub const BORROWED: &u32 = &CHOSEN;

#[hax_test::equiv]
pub fn constants_evaluate() -> bool {
    SUM == 7
        && ARRAY == [7, 6, 1]
        && TUPLE == (7, true)
        && PAIR.1 == 1
        && CHOSEN == 7
        && REPEATED.len() == 2
        && *BORROWED == 7
}
