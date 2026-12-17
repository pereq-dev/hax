# Examples

The sections below describe what each example shows and how to run its backend.

Each example declares its extraction as a proof scenario (a `[scenario.<name>]`
table in its `hax.toml`, see the [tools manual](../docs/manual/tools.md)), so
the generated files live in `<EXAMPLE>/proofs/<scenario>/<backend>/`.

## Lean

### Barrett reduction

Barrett reduction allows to compute remainders without using divisions. It
showcases arithmetic operations, conversions between integer types (namely `i32`
and `i64`).
We prove that the code does not panic and that it correctly computes the remainder,
provided that the input is small enough.

The extraction and proofs can be run as follows:
```sh
cd barrett/
make lean
```

This extracts the Rust code from `src/lib.rs` into
`proofs/barrett/lean/Barrett/Extraction/`. The Lean proof can be found in
`proofs/barrett/lean/Barrett/Verification/ProofObligations.lean`.

### SHA-3

The SHA-3 example contains two small parts of a real-world implementation of SHA-3.
It also contains a Rust specification of these two parts, closely following the
official FIPS standard of the algorithm.

The example showcases array access, bit vector arithmetic, how
to prove equivalence to a specification, and how to verify nested
functions one by one.

The two parts that we consider are:
- **Part 1:** the `iota` function, and
- **Part 2:** a single round of `keccak_f`.

We prove that the implementation is equivalent to the specification.

Note that this is only a very small part of SHA-3. Some of the functions that are part of
a round of `keccak_f`, but that we ignore in this example are simply `unimplemented!()`.

The extraction and proofs can be run as follows:
```sh
cd sha3/
make lean
```

This extracts the Rust code from `src/lib.rs` into
`proofs/sha3/lean/Sha3/Extraction/Funs.lean`. The Lean proof can be found in
`proofs/sha3/lean/Sha3/Verification/Equivalence.lean`.

### Loop Equivalence

The loop equivalence example contains two artificially crafted functions that implement a loop
operating on an array in two different styles. We prove them to be equivalent.

The extraction and proofs can be run as follows:
```sh
cd loop_equivalence/
make lean
```

### ADC (Addition with Carry)

The *ADC* (addition with carry) example verifies a 32-bit limb addition with
carry, a fundamental building block in multi-precision (bignum) arithmetic.

The verified property states that the 64-bit sum `a + b + carry_in` is correctly
split into a 32-bit sum and a 1-bit carry output.

The extraction and proofs can be run as follows:
```sh
cd adc/
make lean
```

### Lean tutorial

The `lean_tutorial` example accompanies the
[Lean tutorial](../docs/manual/lean/tutorial/index.md): it contains the code
the tutorial develops. The extraction and proofs can be run as follows:
```sh
cd lean_tutorial/
make lean
```

## F*

### Requirements

  First, make sure to have hax installed in PATH. Then:

  * With Nix, `nix develop .#examples` setups a shell automatically for you.

  * Without Nix: Install [Hax](../README.md#installation)
  and [F*](https://github.com/FStarLang/FStar/blob/master/INSTALL.md) `v2025.10.06`<!---FSTAR_VERSION-->

### Run the examples

Running `make fstar` in one of the example directories will
generate F\* modules using hax and then typecheck those
modules using F\*.

Note the generated modules live in the
`<EXAMPLE>/proofs/<scenario>/fstar/extraction` folders.

| Name               | Description                                                              | Status of the F\* extraction |
| ------------------ | ------------------------------------------------------------------------ | ---------------------------- |
| chacha20           | An implementation of the ChaCha20 stream cipher.                          | Typechecks                   |
| limited-order-book | A limited order book, the matching component of an exchange.              | Typechecks                   |
| sha256             | An implementation of the SHA-256 hash function.                           | Lax-typechecks               |
| barrett            | Barrett reduction (see the [Lean section](#barrett-reduction) above).     | Typechecks                   |
| kyber_compress     | The coefficient compression function of Kyber (ML-KEM).                   | Typechecks                   |

## ProVerif

The `proverif-psk` example implements the initiator and responder logic of a
simplistic pre-shared-key (PSK) based protocol, and analyzes it with the
ProVerif backend; a handwritten ProVerif model of the same protocol is included
for comparison. See its [Readme](./proverif-psk/Readme.md) for the protocol and
the modeling choices.

With [ProVerif](https://bblanche.gitlabpages.inria.fr/proverif/) installed, the
extraction and analysis can be run as follows:
```sh
cd proverif-psk/
make
```

## Anodized

The `anodized` example writes specifications with the
[anodized](https://github.com/anodized-rs/anodized) `#[spec(..)]` attribute
instead of `hax_lib` macros. hax sets the `anodized_hax` cfg, under which
anodized turns each `#[spec]` into `hax_lib` annotations. Most cases sit next
to a plain `hax_lib` version for comparison. The extraction and verification
for both backends can be run as follows:
```sh
cd anodized/
make
```

Current support (anodized 0.10.0):

| Feature                                                  | F\*         | Lean (aeneas)   |
| -------------------------------------------------------- | ----------- | --------------- |
| `requires`, `ensures` (single condition)                 | Yes         | Yes             |
| Mutable locals, early `return` in the body               | Yes         | Yes             |
| Destructured output (`ensures: \|(a, b)\| ..`)           | Yes         | Yes             |
| `forall` / `exists`                                      | Yes         | Yes             |
| Loop `maintains` (`for`, `while`) and `decreases`        | Yes         | No (1)          |
| Inherent `impl` methods                                  | Partial (2) | Partial (2)     |
| Trait specs                                              | Partial (3) | Partial (3)     |
| Lists of conditions (`requires: [a, b]`)                 | No (4)      | No (4)          |
| `captures`                                               | No (5)      | No (5)          |
| `*x` in `ensures`/`maintains` on a `&mut` argument       | Wrong (6)   | Wrong (6)       |
| Type specs (`maintains` on a `struct`/`enum`)            | No (7)      | No (7)          |

1. The Hax Lean library does not define `hax_lib._internal_loop_invariant`,
   `_internal_while_loop_invariant` and `_internal_loop_decreases`, so
   `lake build` fails. This also applies to plain `hax_lib` loop invariants.
2. anodized does not add `#[hax_lib::attributes]` to inherent impls. Add it by
   hand, below `#[spec]`.
3. hax does not pass a trait's spec on to its impls: restate the spec on the
   impl method, otherwise the impl gets a trivial post-condition and F\*
   rejects it. This also applies to plain `hax_lib`.
4. Each condition becomes a separate `hax_lib::requires`/`ensures`, and hax
   accepts only one per item (HAX0002). Combine the conditions with `&&`.
5. anodized's hax encoding drops `captures`, so the captured name is unbound
   and the crate does not compile.
6. In anodized, `*x` in a postcondition is the final value of `x`; hax reads it
   as the entry value (the final value is `future(x)`). Extraction succeeds but
   the specification is not the intended one: `ensures: *x == 0` constrains the
   input, and a `maintains` clause restates the precondition without
   constraining the output.
7. The type spec is dropped without a warning.

The cases that do not work are kept, disabled, in the `known_failures` module of
`src/lib.rs`. Loop cases are hidden from Lean with
`#[cfg(not(hax_backend_lean))]`. See
[#2203](https://github.com/pereq-dev/hax/issues/2203))

## Checking examples

From the repository root, `just check-example <name>` extracts and verifies a
single example, and `just check-examples` does so for all of them. This is what
CI runs.

Both commands start from a clean state: they first delete the generated files,
including the extractions tracked in git. Restore the tracked files with
`git checkout examples/*/proofs`.
