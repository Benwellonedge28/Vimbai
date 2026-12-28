# revaluation.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Every amount is a decimal from the request to the answer.

| Rule | Where it is tested |
| --- | --- |
| A fair value sent as text is used to its last digit, and one that cannot be read is refused. Leaving it out silently would value the asset at its cost | `a_fair_value_sent_as_text_counts_to_the_last_digit_and_an_unreadable_one_is_refused` |
| An asset with no fair value given is measured at cost | `an_asset_with_no_fair_value_is_measured_at_cost` |

**Contract:** TRUST8-048 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/revaluation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume verified valuation and policy edition at exact scope and date; propose movement against prior owner-approved baseline.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetRevaluationBasisConflict preserves previous valuation evidence. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-048-A1

Concurrent valuation accepted first fences stale proposed journal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Valuation evidence cannot be inferred from original cost

### Ownership

This file owns Valuation evidence cannot be inferred from original cost as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy missing fair value falls back to original cost. Retain compatibility display, but qualified revaluation requires one exact valuation per asset and Book; wrong-asset equal amount does not qualify or use another asset reserve.

### Integration

~~~text
Assets owner evidence
   ↓
Valuation evidence cannot be inferred from original cost
   ↓
Valuation evidence cannot be inferred from original cost consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Asset cost USD100 and carrying USD70 with absent valuation can display USD100 as legacy estimate, but qualified state is MissingValuation. Same USD100 from another asset also fails.


## Reconciled future split — documentation only (NotRun)

Pinned active flat source `rust/crates/domains/assets/src/revaluation.rs` remains sole present module. No source relocation or parallel module is authorized. Preserve existing exports and all predecessor bytes.

Exact plan: [rust/crates/domains/assets/ASSETS-DESIGN.md:422](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/assets/ASSETS-DESIGN.md#L422).

Keep supplied class measurement, basis edition and prior revision metadata distinct from reserve accounting and posting.

Exact verified immediate companions: `rust/crates/domains/assets/src/revaluation/accumulated_adjustment.rs.md`, `rust/crates/domains/assets/src/revaluation/class_revaluation.rs.md`, `rust/crates/domains/assets/src/revaluation/downward.rs.md`, `rust/crates/domains/assets/src/revaluation/eligibility.rs.md`, `rust/crates/domains/assets/src/revaluation/engine.rs.md`, `rust/crates/domains/assets/src/revaluation/reserve/mod.rs.md`, `rust/crates/domains/assets/src/revaluation/subsequent_measurement.rs.md`, `rust/crates/domains/assets/src/revaluation/upward.rs.md`.

Original acceptance trace: `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#a02`. Proposed isolated acceptance (NotRun): Two synthetic revaluation records share displayed amount but differ class and source cut; one carries no independent review. Reader reports incomplete and emits no posting.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the revaluation module surface contract for Assets `revaluation`. The planned target `src/revaluation/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 422.

### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

### Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `accumulated_adjustment.rs`, `class_revaluation.rs`, `downward.rs`, `eligibility.rs`, `engine.rs`, `reserve/`, `subsequent_measurement.rs`, `upward.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](revaluation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified cost and versioned measurement inputs
   ↓
revaluation module surface
   ↓
asset measurement and Accounting review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible revaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A02](../ASSETS-ACCEPTANCE-171.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
