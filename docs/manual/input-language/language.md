---
weight: 1
---

# The Rust subset

The input language is a subset of **safe Rust**, shaped by one design decision: Rust's ownership discipline lets us model programs functionally, with no heap and no pointer reasoning. A construct is in the input language when it has a meaning in that functional model; whether its *implementation* also translates is a separate question ([the basis](index.md#basis)). The target is stable safe Rust: unstable features (trait aliases, `try` blocks, explicit tail calls with `become`, specialization, and others) are outside the scope of this section.

The unit of translation is a crate's items, its functions, types, traits, and their impls, rather than a whole-program execution, so the program entry point (`main`) plays no special role and you verify library code in place. The other whole-program and runtime items go the same way: `#[global_allocator]`, `#[panic_handler]`, and the `no_std` / `no_main` configuration select runtime scaffolding rather than a value computation, so a per-item model has nowhere to attach them. They are transparent: the runtime role is ignored, and an item they mark is judged as an ordinary item. The test and benchmark harness (`#[test]`, `#[bench]`, `#[cfg(test)]`) is compiled out of the build hax extracts, so the items it marks are not extracted; to verify their logic, move it into ordinary items.

Several whole-language mechanics are transparent to the value model and so are not tabulated as features. Each is resolved or desugared, before or during translation, into a construct already covered, leaving no independent trace; they are collected here.

| Mechanic | How it is handled |
| --- | --- |
| Macros (`macro_rules!`, procedural) and `#[derive(...)]` | Expanded before extraction, so the subset applies to their *output*, not the macros themselves. |
| Configuration and codegen attributes (`cfg`, `#[repr]`, `#[inline]`) | Resolved or discarded before the value model sees them. |
| Diagnostic and linkage attributes (`#[allow]` / `#[warn]` / `#[deny]` / `#[forbid]`, `#[cfg_attr]`, `#[must_use]`, `#[deprecated]`, `#[no_mangle]` / `#[export_name]` / `#[cold]` / `#[target_feature]`) | Describe no value computation; resolved or discarded on the same ground as the codegen attributes. |
| `#[non_exhaustive]` | Only obliges a downstream `match` to carry a wildcard arm and forbids out-of-crate literal construction; a constraint the compiler checks and discards before the model. |
| `#[track_caller]` | Semantic rather than a lint, but erases: the caller `Location` it threads is observable only in a panic message, and a panic is an outcome a program cannot observe ([the ownership model](#ownership-model)), so the model sees the annotated function as its unannotated counterpart. |
| Module system (modules, `use` imports, visibility `pub`, paths, crate structure) | Bookkeeping the frontend resolves away: it decides which names a program may refer to, not what the resolved program means. Items may be declared at any nesting, including inside a function body or impl block, and resolve to ordinary items wherever they appear. |
| Type aliases (including associated type aliases) | Substituted by the type they name before the model sees them. |
| Constants (`const` items, `const fn`, inline `const { }` blocks, immutable `static`) | Ordinary constant values that inline into the model; only `static mut`, a mutable global, falls outside it ([outside the value model](#outside-the-value-model)). |
| Implicit coercions | Each desugars to a construct already covered: a deref coercion to a `Deref` / `DerefMut` call ([traits](#traits)), an unsizing coercion to the trait object ([traits](#traits)) or slice ([types](#types)) it names, a trait-upcasting coercion (`&dyn Sub` to `&dyn Super`) into that same `dyn` existential ([traits](#traits)), the never coercion to the never type ([types](#types)), and the remaining pointer coercions (mutability weakening `&mut T` to `&T`, and a function item or non-capturing closure to a function pointer) to their targets. |

## The ownership model {#ownership-model}

Everything about the shape of the input language follows from one move: programs are modeled as pure functions over *values*, with no heap and no addresses. Rust makes this possible because its ownership discipline already guarantees the absence of the aliasing that would otherwise force memory reasoning. With this move understood, the rest of the subset is a set of consequences rather than a list of arbitrary restrictions.

**Values, not addresses.** A parameter of type `&mut T` is a value passed in and returned: no pointer, no location, nothing to alias. This is sound because the borrow checker guarantees that a live `&mut T` is the *unique* way to reach that value. Aliasing that the borrow checker accepts is therefore no obstacle: if a program compiles as safe Rust, the model can represent its data flow. Interior mutability, raw pointers, and concurrency are out ([outside the value model](#outside-the-value-model)) because they break the premise of a unique owner and no addresses.

**Returned mutable borrows.** A function may also hand a mutable borrow *back* to its caller:

```rust
fn first_mut(v: &mut Vec<u32>) -> &mut u32 { &mut v[0] }
```

The caller mutates through the borrow exactly as in Rust, and the model carries the write back into the `Vec`. Returned mutable borrows, including `&mut` in return types, are therefore part of the input language.

**Panics and divergence are explicit outcomes.** A Rust function can panic, overflow, index out of bounds, or not terminate. The model makes each of these an explicit outcome of the function, besides its result. These outcomes are distinct from Rust's own `Result<T, E>`, an ordinary enum: every function has them, whether or not it returns a `Result`. "This function does not panic" is therefore not an assumption; it is a property you state and prove. A panic is an outcome a program cannot observe, so *catching* one (`catch_unwind`, or unwinding across a boundary) is outside the input language. An abort, whether from `panic = "abort"`, a double panic, or `process::abort`, is the same outcome as a panic.

**Destructors: drop glue is erased.** Because a value is data with no location, dropping it is not an observable event: the model simply stops mentioning the value, and the compiler-generated drop glue that would recursively free a `Vec` or a `Box` has nothing to do in a world with no heap. Types therefore carry no destructor in the model. A custom `Drop` impl used only for cleanup is sound in the value model, but one whose `drop` body has an *observable* effect, or whose ordering across scopes matters, has no meaning in the value model, because the model has no effect at scope exit to attach it to. That single case aside, `Drop` is transparent. The [quick reference](reference.md) gives the status of destructors on each backend.

**Lifetimes, layout, ABI, move-vs-copy, and marker traits are erased.** All of these are bookkeeping the borrow checker, the type checker, and the code generator use to license the value model, and none survives into it.

- *Lifetimes.* Explicit lifetime parameters and bounds (`'a`, `'static`, `T: 'a`) govern which borrows the compiler accepts, but once a program type-checks the model works over plain values and drops them; the one place a lifetime stays visible is a higher-ranked bound ([traits](#traits)), which reads as quantification.
- *Layout.* Because a value is data and not bytes at an address, `#[repr(...)]`, alignment, and padding have no counterpart in the model, which is also the deeper reason the layout-dependent constructs of [outside the value model](#outside-the-value-model) (`union`, `transmute`) have no meaning in the value model.
- *ABI.* `extern "C"`, `"system"`, and the other calling conventions fix how arguments cross the machine boundary, not what the call computes, so an `extern "C" fn` reads as the same arrow type its default-ABI counterpart does, and only the consequences that reach the type survive (an unbounded C-variadic list has no arrow type at all, [outside the value model](#outside-the-value-model)).
- *Move vs. copy.* A value in the model can be named as often as needed, so whether Rust would *move* or *copy* it, and whether the type is `Copy`, is a borrow-check question with no counterpart in the model; `Clone` and `Copy` impls are then just ordinary methods. `Pin<P>` rests on the same erasure of moves: with no observable move to prevent, its no-move guarantee constrains nothing, so it reads as the pointer `P` it wraps and `Unpin` erases like the other marker traits.
- *Marker traits.* `Sized` and `?Sized` bounds only decide which types the compiler admits in a given position, and the auto traits `Send` and `Sync` track the thread-safety of the concurrency the model excludes ([outside the value model](#outside-the-value-model)), so neither the bounds nor the traits leave a trace in a model over plain values. `PhantomData<T>` is a field-level marker of the same kind: it carries no value and exists only to record variance and ownership for the borrow checker, so it erases along with the lifetimes it stands in for.

## Types {#types}

The algebraic core of Rust's type system carries over directly, because each construct has an obvious value in the functional model. The signature/implementation split applies at the type level too: a type whose *representation* cannot be modeled can still be used as an opaque type, its operations supplied by models, even though its internals do not translate.

<!-- fls-features: types -->

## Functions, closures, generics {#functions}

Functions, generics, and closures are all part of the input language. Generics are resolved the way the backend expects and impose no restriction of their own. Closures are modeled including their captured environment; a closure that mutates through a captured `&mut` passes the captured state in and returns it, as a `&mut` parameter is ([the ownership model](#ownership-model)). The callable interface behind them, the `Fn` / `FnMut` / `FnOnce` family, adds nothing of its own: such a bound is an ordinary trait bound ([traits](#traits)), and the three traits differ only in how the body reaches its captures (by `&`, `&mut`, or move), the capture distinction just described. Function pointers and `impl Trait` round out the ways to pass behavior: a function pointer is a function value like any other in the value model, while `impl Trait` is generics in argument position and, in return position, a fixed concrete type that the caller does not see.

<!-- fls-features: functions -->

## Traits and trait resolution {#traits}

Traits and their resolution carry over in full: associated types and constants, default methods, blanket impls, and higher-ranked trait bounds. Trait objects are part of the input language as well. Which traits may form a `dyn` object is settled by Rust's own dyn-compatibility (object-safety) rules, not by the model. A generic method, or a method that uses `Self` other than as its receiver, such as one returning `Self`, makes a trait not dyn-compatible unless the method is bounded by `where Self: Sized`; a method taking `self` by value keeps it dyn-compatible. Operator overloading needs no separate treatment: the operators and coercions defined by traits (`Add` and its siblings, the comparison and equality operators `==` / `!=` / `<` / `<=` through `PartialEq` / `Eq` / `PartialOrd` / `Ord`, `Index`, `Deref`) desugar to ordinary trait-method calls and inherit the status of the impl behind them.

<!-- fls-features: traits -->

## Control flow and pattern matching {#control-flow}

Conditionals and pattern matching translate directly, including the pattern forms that reach into structure; each reads as a match on a value. The binding conditionals (`if let`, `while let`, `let else`), including the `&&`-chained let-chain form, and labeled blocks are further sugar over `match` and carry no separate model. A destructuring assignment (`(a, b) = (b, a)`), together with the underscore-place assignment (`_ = f()`) it generalizes, likewise desugars to ordinary assignments to the individual places and needs no separate model. Error propagation with `?` is included as well, being sugar for a match that returns early on the error case, converting the error through `From` on the way out, an ordinary trait-method call ([traits](#traits)).

<!-- fls-features: control-flow -->

## Loops and recursion {#loops}

All loop forms and recursion are part of the input language. A loop or a recursion that does not terminate is an explicit outcome, as a panic is ([the ownership model](#ownership-model)). A backend may require a termination measure (`#[decreases]`, `loop_decreases!`; see [contracts](specification.md#contracts)).

A `for` loop is sugar rather than a primitive: it desugars to a `loop` that calls `Iterator::next` on the `IntoIterator` and matches the resulting `Some` / `None`, so it inherits the loop reading above, and `loop_invariant!` and `loop_decreases!` ([contracts](specification.md#contracts)) attach to that desugared loop. The range expressions that drive the common `0..n` form (and the `0..=n`, `n..`, `..n`, and `..` variants) build ordinary `core` range structs, algebraic data types ([types](#types)) like any other, which reach the model either as the iterator a `for` loop drives or as the index argument to a slicing operation; they are distinct from the range *patterns* of [control flow](#control-flow). Iterator *adapters* (`map`, `filter`, `enumerate`, `zip`, `fold`, and the rest) are ordinary trait methods returning adapter values; each advance calls the underlying `next` as any `&mut self` method is called ([the ownership model](#ownership-model)), and their laziness is just the ordinary reading of a value that yields its elements on demand. An adapter is supported whether its body translates or it is reached through the modeled `core` iterator surface ([the library surface](#library-surface)).

<!-- fls-features: loops -->

## Mutation and the `&mut` model {#mutation}

The practical rules for mutation all follow from the [ownership model](#ownership-model), including the point made there that any aliasing the borrow checker accepts is expressible.

<!-- fls-features: mutation -->

## Arithmetic, machine integers, and floating point {#arithmetic}

**Machine integers.** The scalar integer types are modeled as checked machine integers: every operation that can overflow panics on overflow, an explicit outcome ([the ownership model](#ownership-model)) that you prove absent. To reason without the noise of overflow, lift into the mathematical-integer model (`Int`, `int!`, `ToInt`; see [refinement and abstraction](specification.md#refinement)), prove the arithmetic there, and connect back at the boundary.

**Casts (`as`).** The `as` operator converts between scalar types. Casts among the integer types, from `bool` to an integer, from `char` to any integer type, from `u8` to `char` (the only cast to `char`), and from a fieldless enum to an integer (its discriminant) are in the input language. They are *total* and follow Rust's truncation and sign-extension rules, so unlike a checked `TryFrom` conversion an `as` cast never fails but may silently lose information, and the model shows that loss. Casts to or from floating point are float operations (below). An unsizing cast to a trait object is supported as trait objects are ([traits](#traits)), and a raw-pointer cast is out as raw pointers are ([outside the value model](#outside-the-value-model)).

**Floating point.** The `f32` and `f64` types and their operations are in the input language. The operations rest on a model of IEEE-754 arithmetic that is incomplete: it does not describe rounding, NaN, and signed zero faithfully.

## Outside the value model {#outside-the-value-model}

These constructs have no meaning in the value-based [ownership model](#ownership-model), because they contradict it rather than merely lacking a translated body; for most of them, the model cannot even express the type. That makes them different in kind from floating point, whose type the model expresses and whose operations a model supplies. The **Prospects** column records whether an item is on the *separation-logic horizon* (outside today's value model, but targeted by ongoing separation-logic and ghost-state research aimed at unsafe and aliasing) or has *no anticipated model* (not on any current research path).

| Construct | Why it is out | Prospects |
| --- | --- | --- |
| Raw-pointer manipulation (`*const`/`*mut`, the `&raw` borrow) | Reasons about addresses; there are no addresses in the value model. | Separation-logic horizon |
| Operations that need `unsafe` and have no value semantics (raw-pointer dereference and arithmetic, `transmute`, uninitialized memory, `union` reads) | Each reads or writes memory outside the ownership discipline that makes the functional translation sound. | Separation-logic horizon |
| Interior mutability (`UnsafeCell`, `Cell`, `RefCell`) | Mutation through a shared reference destroys the unique-owner guarantee the value model depends on. | Separation-logic horizon |
| Concurrency and atomics | Observable interleavings require a memory model the sequential value semantics does not provide. | Separation-logic horizon |
| `async` / `.await` | Compiles to a poll-driven state machine whose suspension points need an execution model, not just a value model. | No anticipated model |
| Mutable statics (`static mut`, `thread_local!`) | A mutable global is shared mutable state with no owner to thread, the same premise break as interior mutability; [thread the state explicitly](idioms.md#shared-state) instead. | Separation-logic horizon |
| Inline assembly (`asm!`, `global_asm!`, `#[naked]` + `naked_asm!`) | Arbitrary machine instructions have no Rust-level value semantics to translate. | No anticipated model |
| C-variadic functions (`extern "C" fn(..., ...)`) | An unbounded, untyped argument list has no fixed arrow type to express. | No anticipated model |

The `unsafe` qualifier itself, on a function, a block, a trait, or a trait implementation, is not among them: the value model erases it, as it erases lifetimes, so an `unsafe fn` whose body stays clear of the operations above is in the input language like a safe one, and an `unsafe trait` like a safe trait. A modeled unsafe library function such as `get_unchecked` is a checked call under its model's precondition, so a call that violates it panics ([the ownership model](#ownership-model)) rather than causing undefined behavior.

The value model this section describes is sequential and address-free, so none of these has a meaning in it today. Where a *safe* facade exists over one of these, such as the safe slice API over unsafe indexing, the facade is in the input language through a model of it, which is trusted to describe the unsafe core correctly ([trusted computing base](../faq/trust.md#hax-specific-components)).

## The library surface {#library-surface}

The input language includes a library surface: a large part of `core`, and the containers of `alloc` and `std`. It is provided through hand-written models rather than by extracting the real (often unsafe) bodies. The rest of the library is out of scope. Formatting is the common example of surface that falls outside this: the `Display` / `Debug` machinery reached through `format!` and `println!` is out of scope rather than something a model supplies. A distinct class sits below even that: surface whose meaning is an effect on the outside world or a nondeterministic result, file and network I/O, the system clock (`SystemTime::now`), randomness, and environment or process access other than `abort` (a panic outcome, [the ownership model](#ownership-model)), is not merely unmodeled but impure, with no meaning in the value model at all. It is excluded on the same ground as the constructs of [outside the value model](#outside-the-value-model), not awaiting a model, because there is no pure value for a model to denote.

<!-- fls-features: library -->
