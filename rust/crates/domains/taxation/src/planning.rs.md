# planning.rs design contract

**Contract:** TRUST8-119 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/planning.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify hypothetical scenarios independently of obligations, recording input scope, edition, exclusions and uncertainty.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PlanningScenarioIncomplete cannot qualify assessed amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-119-A1

Unapproved forecast cannot be disclosed as assessed or filed obligation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Tax planning assumption separation

### Ownership

This file owns candidate tax planning comparisons and unresolved conflict readback.

### Does not own

This file does not own legal determinations, accepted filings, assessment, posting or refunds.

### Invariants

Legacy plan aggregates caller-provided savings and costs and caps projected tax at zero. Qualified comparisons must identify overlapping claims and unresolved competing frameworks instead of summing both; the zero floor cannot create refund evidence.

### Integration

~~~text
Scoped strategy assumptions and qualified policy context
   ↓
Tax planning assumption separation
   ↓
Tax planning comparison readers
~~~

### Scalability

Track disjoint contributions and conflicts by scoped claim ID; incomplete reads cannot produce an approved total.

### Determinism

Fix input snapshot, fiscal period and selected framework edition; issue a new candidate for changed context.

### Resource safety

Require independent qualified context before reusing results; arithmetic neither files a return nor authorizes a refund.

### Errors

FrameworkUnresolved; ClaimOverlap; BasisUnavailable.

### Serialization

Record candidate ID, versions, exact base and assumptions and distinct unresolved claims; no accepted filing or refund state is encoded here.

### Testing

**Proposed; NotRun.** Two strategies claim the same USD 10 benefit under competing fixture frameworks. Return an unresolved conflict, never USD 20 accepted savings. If a verified scenario exceeds the current USD 10 bill, a displayed zero is not a USD refund.

Provenance: pinned owner source, line 125; original design case `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#D`.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/taxation/src/planning.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2167](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2167).

Inert owner-local facade preserves hypothetical scenario, assumptions, evaluation and review record descriptors separated from actual tax assessment or filing. Import changes no financial or authority state. Exact direct Rust planned child contracts: planning_context.rs, tax_plan.rs, tax_strategy.rs, planning_assumption.rs, scenarios/mod.rs, evaluation/mod.rs, legality/mod.rs, lifecycle/mod.rs.

Exact direct child contracts: `rust/crates/domains/taxation/src/planning/evaluation/mod.rs.md`, `rust/crates/domains/taxation/src/planning/legality/mod.rs.md`, `rust/crates/domains/taxation/src/planning/lifecycle/mod.rs.md`, `rust/crates/domains/taxation/src/planning/planning_assumption.rs.md`, `rust/crates/domains/taxation/src/planning/planning_context.rs.md`, `rust/crates/domains/taxation/src/planning/scenarios/mod.rs.md`, `rust/crates/domains/taxation/src/planning/tax_plan.rs.md`, `rust/crates/domains/taxation/src/planning/tax_strategy.rs.md`.

Original acceptance reference: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#d`. Proposed isolated fixture (NotRun): Two synthetic scenarios share title but different source/jurisdiction assumptions; one incomplete. Reader exposes provisional comparison only, no legal or financial advice.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the planning module surface contract for Taxation `planning`. The planned target `src/planning/mod.rs` appears in the [pinned master](../TAXATION-DESIGN.md) at source line 2167.

### Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

### Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `evaluation/`, `legality/`, `lifecycle/`, `planning_assumption.rs`, `planning_context.rs`, `scenarios/`, `tax_plan.rs`, `tax_strategy.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](planning.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
planning module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [D](../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
