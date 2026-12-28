# planning.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A strategy is recommended when its gain is above its cost. The gain is compared before it is rounded, so a gain of 1.004 times the cost counts, and is shown with two places.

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/taxation/src/planning.rs` to the master-planned future façade `rust/crates/domains/taxation/src/planning/mod.rs` (master `rust/crates/domains/taxation/TAXATION-DESIGN.md:2167`). The current flat module remains the single active implementation. Current source SHA-256: `005b1a1fe898cdb4f7f213a58a7c3930eb09d78a35caa69faafab7f5884ade83`, predecessor design SHA-256: `839b6fb3c67f26b3f8d80140b9d479b8a854e8a71a81a17379fd9be234b26266`. The current owner contract describes: Classify hypothetical scenarios independently of obligations, recording input scope, edition, exclusions and uncertainty.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `planning.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_strategy` (L55), `list_strategies` (L63), `plan` (L125).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
planning flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`planning_context.rs.md`](planning/planning_context.rs.md) (SHA-256 `3e593e93a980f1237d924a18bde7b4cf5f97f8be6d1c70942da56c5d6da0c94b`).
- [`tax_plan.rs.md`](planning/tax_plan.rs.md) (SHA-256 `f38677fba004191975ab993108614e0366beaa4162d10db1659b3a871144e044`).
- [`tax_strategy.rs.md`](planning/tax_strategy.rs.md) (SHA-256 `e78b68b0483532e8460c7ed0a6ae76f100a5b39f93bf7d16fb3f404fb8309525`).
- [`planning_assumption.rs.md`](planning/planning_assumption.rs.md) (SHA-256 `54a27b7296b2c4b94473d5fe179b5e368e1deb1ce9e8bf8a2b07890ea35c5c46`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-9422 (NotRun).** Compare the pinned `create_strategy` declaration at source line 55 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_strategy_is_stored_with_the_identifier_it_came_with`, `a_strategy_named_without_an_identifier_is_given_one`, `the_plan_rounds_its_figures_to_the_cent`, `savings_larger_than_the_bill_plan_no_refund`, `a_strategy_that_costs_nothing_states_no_return_and_is_not_advised`, `only_a_low_or_medium_risk_strategy_that_returns_more_than_it_costs_is_advised`, `a_plan_without_a_company_is_refused`, `the_listed_strategies_come_back_newest_first_with_a_count` No source migration, build, or runtime acceptance was performed.
