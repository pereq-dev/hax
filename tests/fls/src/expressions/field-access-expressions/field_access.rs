//! @fls: fls_6uzouesw2sod, fls_dimto84ifanr, fls_fovs9il2h9xg, fls_hr8qvwlhd9ts, fls_qqrconpa92i3, fls_r1b4n12i93pg, fls_s2vpn4ihenpe, fls_x27yayh4z787, fls_yeuayil6uxzx
//! @title: Field access on record structs, tuple structs, and tuples
//! @feature: adts
//! @lean(tier): supported
//! @fstar(tier): supported
//! @proverif(tier): supported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`): the symbolic model computes only on constructors, term equality, and `± 1` and the comparisons `<`, `<=`, `>`, `>=` on the literals 0 to 16, and leaves other arithmetic, casts, and the library operations it declares abstractly uninterpreted; the term-model section of the ProVerif input-language page.

pub struct Person {
    pub age: u32,
    pub id: (u32, u8),
}

pub struct Wrapper(pub Person);

#[hax_lib::requires(w.0.age < 1000 && w.0.id.0 < 1000)]
pub fn read(w: &Wrapper) -> u32 {
    w.0.age + w.0.id.0 + w.0.id.1 as u32
}

#[hax_lib::requires(w.0.age < u32::MAX)]
pub fn write(w: &mut Wrapper) {
    w.0.age += 1;
    w.0.id.1 = 42;
}

#[hax_test::equiv]
pub fn selected_fields() -> bool {
    let mut alice = Wrapper(Person {
        age: 30,
        id: (7, 1),
    });
    write(&mut alice);
    read(&alice) == 80 && alice.0.id.1 == 42
}
