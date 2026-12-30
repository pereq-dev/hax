---
weight: 1
---

# Proving properties

In the previous chapter, we proved one property of the `square` function:
panic freedom.

This contract stipulates that, given a small input, the function will
_return a value_: it will not panic or diverge. We could enrich the
contract of `square` with a post-condition about the fact it is an
increasing function:
```{.rust}
#[hax_lib::requires(x < 16)]
#[hax_lib::ensures(|res| res >= x)]
pub fn square(x: u8) -> u8 {
    x * x
}
```

Reextract:
```
cargo hax into lean
```

We will have to adjust the proof a little to make it work:
```{.lean}
theorem square.spec.proof (x : Std.U8) : square.spec x := by
  unfold square.spec square
  hax_vcgen
  all_goals grind [Nat.le_mul_self]
```
What we did here is to add the lemma `Nat.le_mul_self`, which states that `n <= n * n` for 
all natural numbers `n`.

There is no magic Lean proof that will prove all functions correct. The proofs need to be
tailored to the specific function and its specification.
In practice, AI can help you to generate such proofs. But be careful: the AI may produce Lean
proofs that seem to prove something that they don't actually prove. We plan to integrate
https://github.com/leanprover/comparator soon to prevent such pitfalls.



Finally, rerun `lake build` to verify the proof.

## Calling verified functions

Let's add a second function that calls `square`:
```{.rust}
#[hax_lib::ensures(|res| res >= x % 16)]
pub fn square_low_bits(x: u8) -> u8 {
    square(x % 16)
}
```
After reextracting, add this proof to `Verification/ProofObligations.lean`, below the one for
`square`:
```{.lean}
theorem square_low_bits.spec.proof (x : Std.U8) : square_low_bits.spec x := by
  unfold square_low_bits.spec square_low_bits
  hax_vcgen
  all_goals grind
```
It fails, because `hax_vcgen` does not know what `square` does:
```
No spec found for program square r✝.

The function called here needs a specification: tag a lemma `⦃ P ⦄ f x ⦃ Q ⦄` about it with `@[spec]`, or unfold it with `hax_vcgen [f]`.
```
There are two ways to proceed:

- **Unfold the function.** `hax_vcgen [square]` steps into the body of `square`. The proof then has
  to redo the reasoning about that body, so we also need the lemma from above:
  `all_goals grind [Nat.le_mul_self]`. This is the simplest solution for small functions.
- **Use its specification.** We have already proved that `square` meets its contract. State this as a
  lemma and tag it with `@[spec]`, between the two proofs:
  ```{.lean}
  @[spec]
  theorem square_spec (x : Std.U8) (h : (square.pre x).holds) :
      ⦃ True ⦄ square x ⦃ fun res => (square.post x res).holds ⦄ :=
    square.spec.proof x h
  ```
  Now the proof for `square_low_bits` works as it is. `hax_vcgen` asks us to prove the
  precondition of `square`, and lets us use its postcondition, without looking at its body.

If the function is a method of a trait, called on a concrete type, the error message names the
method to unfold, for example `hax_vcgen [MyTrait.my_method]`.

## See more examples
The property that we prove above demonstrates a very simple case of a proof using hax and Lean. For a more complex example, have a look at the
[`examples`](https://github.com/pereq-dev/hax/tree/main/examples) 
section of hax. 


