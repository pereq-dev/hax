module
public import Lean
public import Aeneas
public import Hax.MissingAeneas

@[expose] public section

/-!

# `hax_vcgen`

This file implements the tactic `hax_vcgen`, which runs `vcgen` on the goal and on the contracts,
i.e. the hypotheses of the form `x.holds`, and the tactic `hax_vcgen at h`, which runs `vcgen` on the
contract or triple `h`, possibly below binders.

-/

open Lean Elab Parser Tactic Meta

initialize Lean.registerTraceClass `Hax.hax_vcgen

namespace Hax.Tactic

/-- If `type` is `x.holds`, possibly unfolded, returns `x`. -/
private meta def holds? (type : Expr) : MetaM (Option Expr) := do
  -- `RustM.holds x` unfolds to `wp x (fun p => p) ⊥`.
  unless type.isAppOf ``Aeneas.Std.RustM.holds || type.isAppOf ``Std.WP.wp do
    return none
  withNewMCtxDepth do
    let x ← mkFreshExprMVar (mkApp (mkConst ``Aeneas.Std.RustM [.zero]) (mkSort .zero))
    let holds ← mkAppM ``Aeneas.Std.RustM.holds #[x]
    if ← withReducible (isDefEq type holds) then return some (← instantiateMVars x)
    return none

/-- Whether `vcgen` has something to do on the goal `type`. -/
private meta def isVcgenGoal (type : Expr) : MetaM Bool := do
  let type ← whnfR type
  return type.isAppOf ``Std.WP.Triple || type.isAppOf ``Std.WP.wp ||
    (type.isAppOf ``Lean.Order.PartialOrder.rel && type.appArg!.isAppOf ``Std.WP.wp)

/-- Run `vcgen` on `goal`. `vcgen` warns at every use that it is experimental, which users of
`hax_vcgen` could not disable, so the option that acknowledges this is set here. -/
private meta def evalVcgen (cfg : TSyntax ``optConfig) (args : Syntax) (goal : MVarId) :
    TacticM (List MVarId) := do
  let none := Syntax.node .none nullKind #[]
  let tac : TSyntax `tactic := ⟨.node .none ``Lean.Parser.Tactic.vcgen
    #[.atom .none "vcgen", cfg, args, none, none, none, none, none]⟩
  withOptions (·.setBool `experimental.vcgen true) (evalTacticAt tac goal)

/-- If `prog` calls a trait method on a concrete instance, returns the name of the method. -/
private meta def concreteTraitMethod? (prog : Expr) : MetaM (Option Name) := do
  let some method := prog.getAppFn.constName? | return none
  let some info ← getProjectionFnInfo? method | return none
  let some inst := prog.getAppArgs[info.numParams]? | return none
  -- The methods of a variable, or of a supertrait of a variable, cannot be unfolded.
  unless (← isConstructorApp? (← whnf inst)).isSome do return none
  return some method

/-- The trait method that `vcgen` has no spec for on `goal`, if it is called on a concrete instance.
`error` is the message with which `vcgen` fails. -/
private meta def missingTraitMethod? (cfg : TSyntax ``optConfig) (args : Syntax) (goal : MVarId)
    (error : String) : TacticM (Option Name) := withoutModifyingState do
  -- The error contains the program only as text, so get the goals at which `vcgen` is stuck.
  let extra ← `(optConfig| (errorOnMissingSpec := false))
  let cfg := ⟨cfg.raw.setArg 0 (mkNullNode (cfg.raw[0].getArgs ++ extra.raw[0].getArgs))⟩
  for goal in ← evalVcgen cfg args goal do
    let method? ← goal.withContext do
      let some wp := (← instantiateMVars (← goal.getType)).find? (·.isAppOf ``Std.WP.wp)
        | return none
      wp.getAppArgs.findSomeM? fun arg => do
        if arg.hasLooseBVars then return none
        unless error.startsWith s!"No spec found for program {← (← addMessageContext m!"{arg}").toString}." do
          return none
        concreteTraitMethod? arg
    if method?.isSome then return method?
  return none

/-- Run `vcgen` on `goal`, and explain what to do about a missing spec. -/
private meta def runVcgen (cfg : TSyntax ``optConfig) (args : Syntax) (goal : MVarId) :
    TacticM (List MVarId) := do
  try
    evalVcgen cfg args goal
  catch e =>
    let error ← e.toMessageData.toString
    unless error.startsWith "No spec found for program" do throw e
    if let some method ← try missingTraitMethod? cfg args goal error catch _ => pure none then
      throwError "{e.toMessageData}\n\nThis is a call of the trait method `{.ofConstName method}` on a \
        concrete type. Unfold it with `hax_vcgen [{.ofConstName method}]`, or in the whole file with \
        `attribute [local spec] {.ofConstName method}`."
    throwError "{e.toMessageData}\n\nThe function called here needs a specification: tag a lemma \
      `⦃ P ⦄ f x ⦃ Q ⦄` about it with `@[spec]`, or unfold it with `hax_vcgen [f]`."

/-- Clean up the verification condition `goal`: state what the exception postconditions allow in
terms of `True` and `False`, and conditions on `Bool`s as propositions. Returns no goal if it becomes
`True` or is a hypothesis. -/
private meta def finishGoal (goal : MVarId) : TacticM (List MVarId) := do
  let tac ← `(tactic| (
    try simp only [
      -- Mathlib's `⊥` and `⊤` to those of Lean, which the other lemmas are about.
      Aeneas.Std.RustM.bot_eq_order_bot, Aeneas.Std.RustM.top_eq_order_top,
      Aeneas.Std.RustM.mayFail_bot, Aeneas.Std.RustM.mayDiverge_bot,
      Aeneas.Std.RustM.mayFail_top, Aeneas.Std.RustM.mayDiverge_top,
      or_false, or_true, and_true, imp_false, implies_true, decide_eq_true_eq]
    try with_reducible assumption))
  evalTacticAt tac goal

/-- The loop of `hax_vcgen`. `visited` contains the contracts that were run but could not be cleared
because other hypotheses depend on them. -/
private meta partial def loop (cfg : TSyntax ``optConfig) (args : Syntax) (goal : MVarId)
    (visited : Std.HashSet FVarId := {}) : TacticM (List MVarId) := do
  Core.checkMaxHeartbeats "hax_vcgen"
  let (_, goal) ← goal.intros
  goal.withContext do
    -- Put the programs of all contracts in front of the goal, so that one run of `vcgen` steps
    -- through all of them. The last one is put first, to run them in order.
    let mut newGoal := goal
    let mut visited := visited
    for hyp in (← getLCtx).decls.toArray.filterMap id |>.reverse do
      if hyp.isImplementationDetail || visited.contains hyp.fvarId then continue
      let some x ← holds? (← instantiateMVars hyp.type) | continue
      trace[Hax.hax_vcgen] "contract {hyp.userName}: {x}"
      let [g] ← newGoal.withContext do
          newGoal.apply (← mkAppOptM ``Aeneas.Std.RustM.holds_elim
            #[x, ← newGoal.getType, mkFVar hyp.fvarId])
        | throwTacticEx `hax_vcgen newGoal "unexpected number of goals after `RustM.holds_elim`"
      newGoal ← g.tryClear hyp.fvarId
      visited := visited.insert hyp.fvarId
    let type ← instantiateMVars (← newGoal.getType)
    unless ← newGoal.withContext (isVcgenGoal type) do return ← finishGoal newGoal
    trace[Hax.hax_vcgen] "vcgen: {newGoal}"
    let goals ← runVcgen cfg args newGoal
    -- `vcgen` has nothing left to do on a goal that it returns unchanged.
    if let [g] := goals then
      if (← instantiateMVars (← g.getType)) == type then return ← finishGoal g
    goals.flatMapM (loop cfg args · visited)

/-- Turn `h : x.holds` or `h : ⦃ True ⦄ x ⦃ Q ⦄` into additional hypotheses of `goal`: put `x` in
front of `goal`, and run `vcgen`. -/
private meta def runHyp (cfg : TSyntax ``optConfig) (args : Syntax) (goal : MVarId) (hyp : FVarId)
    (h : Expr) : TacticM (List MVarId) := goal.withContext do
  let target ← goal.getType
  let type ← instantiateMVars (← inferType h)
  let proof : Expr ←
    if let some x ← holds? type then
      mkAppOptM ``Aeneas.Std.RustM.holds_elim #[x, target, h]
    else
      try
        mkAppM ``Aeneas.Std.triple_in_hypothesis #[target, h]
      catch _ =>
        throwTacticEx `hax_vcgen goal
          m!"expected `x.holds` or `⦃ True ⦄ x ⦃ Q ⦄`, got{indentExpr type}"
  let [goal] ← goal.apply proof
    | throwTacticEx `hax_vcgen goal "unexpected number of goals after stepping into the hypothesis"
  let goals ← runVcgen cfg args (← goal.tryClear hyp)
  goals.flatMapM fun goal => do finishGoal (← goal.intros).2

/-- `hax_vcgen at h`. A hypothesis `h : ∀ xs, x.holds` is replaced by
`h : ∀ xs (p : Prop), VC₁ → … → VCₙ → p`, where the `VCᵢ` are the verification conditions of the goal
`p` in the presence of `x.holds`. Without binders, `p` is the main goal, and the `VCᵢ` are returned. -/
private meta def atHyp (cfg : TSyntax ``optConfig) (args : Syntax) (goal : MVarId) (hyp : FVarId) :
    TacticM (List MVarId) := goal.withContext do
  let decl ← hyp.getDecl
  let newHyp? ← withReducible <| forallTelescope (← instantiateMVars decl.type) fun xs _ => do
    if xs.isEmpty then return none
    withLocalDeclD `p (mkSort .zero) fun p => do
      let lctx ← getLCtx
      let proof ← mkFreshExprSyntheticOpaqueMVar p
      let goals ← withDefault <| runHyp cfg args proof.mvarId! hyp (mkAppN (mkFVar hyp) xs)
      -- Revert what `vcgen` introduced, so that the types of the goals make sense here.
      let goals ← goals.toArray.mapM fun goal => goal.withContext do
        let new := (← getLCtx).getFVarIds.filter (!lctx.contains ·)
        return (← goal.revert new (preserveOrder := true)).2
      let vcs ← goals.mapM fun goal => do instantiateMVars (← goal.getType)
      withLocalDeclsDND (vcs.mapIdx fun i vc => (Name.mkSimple s!"vc{i + 1}", vc)) fun hs => do
        for goal in goals, h in hs do goal.assign h
        return some (← mkLambdaFVars (xs ++ #[p] ++ hs) (← instantiateMVars proof))
  let some newHyp := newHyp? | runHyp cfg args goal hyp (mkFVar hyp)
  let goal ← goal.assert decl.userName (← inferType newHyp) newHyp
  let (_, goal) ← (← goal.tryClear hyp).intro1P
  return [goal]

/-- Name the verification conditions `goals` `vc1`, `vc2`, …. Each run of `vcgen` starts at `vc1`, so
that the names repeat otherwise. -/
private meta def nameGoals (goals : List MVarId) : MetaM Unit := do
  for goal in goals, i in [1:goals.length + 1] do
    goal.setTag (Name.mkSimple s!"vc{i}")

end Hax.Tactic

/-- `hax_vcgen` runs `vcgen` on the goal and on all contracts among the hypotheses, i.e. hypotheses
of the form `x.holds`. The facts that a contract states become hypotheses of the returned
verification conditions, which are named `vc1`, `vc2`, ….

`hax_vcgen [f, g_spec, -h_spec]` unfolds `f`, uses the specification `g_spec`, and ignores the
registered specification `h_spec`, as in `vcgen`.

Two kinds of hypotheses are left alone: contracts under a binder, such as `h : ∀ j, (x j).holds`, and
triples, which `vcgen` uses as specifications. `hax_vcgen at h` runs `vcgen` on such a hypothesis:
* `h : ⦃ True ⦄ x ⦃ Q ⦄` is replaced by the facts that it states, like a contract.
* `h : ∀ j, (x j).holds` and `h : ∀ j, ⦃ True ⦄ x j ⦃ Q j ⦄` are replaced by
  `h : ∀ j (p : Prop), (… → p) → … → p`, with one premise for each path through the program `x j`, which
  assumes the facts of that path. `apply h j` thus splits a goal `p` into the paths. -/
syntax (name := haxVcgen) "hax_vcgen" optConfig
  (" [" withoutPosition((simpStar <|> simpErase <|> simpLemma),*,?) "] ")? (" at " ident)? : tactic

@[tactic haxVcgen]
meta def elabHaxVcgen : Tactic := fun stx => withMainContext do
  let goal ← getMainGoal
  let goals ←
    if stx[3].isNone then
      Hax.Tactic.loop ⟨stx[1]⟩ stx[2] goal
    else
      Hax.Tactic.atHyp ⟨stx[1]⟩ stx[2] goal (← getFVarId stx[3][1])
  Hax.Tactic.nameGoals goals
  replaceMainGoal goals
