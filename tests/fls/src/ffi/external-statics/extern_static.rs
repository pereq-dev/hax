//! @fls: fls_8ddsytjr4il6, fls_H0cg9XMaGz0y
//! @title: An external block declaring a safe foreign static
//! @feature: extern
//! @no-equiv: A foreign static extracts as an axiom without a definition to evaluate, so the test checks that the extraction builds.
//! @lean(tier): supported
//! @fstar(tier): supported
//! @fstar(stage): rejected
//! @fstar(reason): the hax engine represents the read of the foreign static with a raw pointer, which it rejects (`a node of kind [Raw_pointer] have been found`); the supplying-models section of the input-language reference.
//! @proverif(tier): supported
//! @proverif(stage): rejected
//! @proverif(reason): the hax engine represents the read of the foreign static with a raw pointer, which it rejects (`a node of kind [Raw_pointer] have been found`); the supplying-models section of the input-language reference.

unsafe extern "C" {
    #[allow(non_upper_case_globals)]
    pub safe static optind: i32;
}

pub fn next_index() -> i32 {
    optind
}
