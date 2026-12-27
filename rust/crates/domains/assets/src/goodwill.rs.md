# goodwill.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whether a part of the business is worth less than the books say.

| Rule | Where it is tested |
| --- | --- |
| The loss comes off goodwill first and the rest off the other assets | `the_loss_comes_off_goodwill_first` |
| The higher of the two values counts, unless one of them is asked for | `one_of_the_two_can_be_asked_for` |
| A value that is needed and was not sent is refused by name. It counted as zero until 2026-12-27 | `a_figure_nobody_sent_is_not_a_loss` |

**Contract:** TRUST8-042 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/goodwill.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind approved purchase allocation and impairment evidence at qualified dates; keep Goodwill ownership and accounting proposal distinct.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GoodwillAllocationUnreviewed prevents recognized proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-042-A1

One allocation input stale: no financial posting and draft remains. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Goodwill recoverability comparison evidence

### Ownership

This file owns Goodwill recoverability comparison evidence as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned TestMethod selects fair-value-only or higher of fair value and value in use. Preserve method and same-scope evidence, rejecting incomparable projections before producing an administrative impairment candidate.

### Integration

~~~text
Assets owner evidence
   ↓
Goodwill recoverability comparison evidence
   ↓
Goodwill recoverability comparison evidence consumer with a pinned Book scope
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

**Proposed; NotRun.** Carrying USD100, fair USD70, use USD85 gives candidate USD15 under higher-of and USD30 under fair only. Missing evidence for higher-of must not silently reduce to fair-only.


## Reconciled future split — documentation only (NotRun)

Pinned active flat source `rust/crates/domains/assets/src/goodwill.rs` remains sole present module. No source relocation or parallel module is authorized. Preserve existing exports and all predecessor bytes.

Exact plan: [rust/crates/domains/assets/ASSETS-DESIGN.md:463](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/assets/ASSETS-DESIGN.md#L463).

Keep reported allocation, cash-generating-unit identity, supplied measurement basis and review coverage separate from recognition.

Exact verified immediate companions: `rust/crates/domains/assets/src/goodwill/allocation.rs.md`, `rust/crates/domains/assets/src/goodwill/cash_generating_units.rs.md`, `rust/crates/domains/assets/src/goodwill/disposal_allocation.rs.md`, `rust/crates/domains/assets/src/goodwill/impairment_testing.rs.md`, `rust/crates/domains/assets/src/goodwill/recognition.rs.md`, `rust/crates/domains/assets/src/goodwill/restructuring.rs.md`.

Original acceptance trace: `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#a02`. Proposed isolated acceptance (NotRun): Two synthetic goodwill allocation descriptors share amount but differ original unit IDs and one lacks supplied measurement reference; coverage remains incomplete.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the goodwill module surface contract for Assets `goodwill`. The planned target `src/goodwill/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 463.

### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

### Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `allocation.rs`, `cash_generating_units.rs`, `disposal_allocation.rs`, `impairment_testing.rs`, `recognition.rs`, `restructuring.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](goodwill.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified cost and versioned measurement inputs
   ↓
goodwill module surface
   ↓
asset measurement and Accounting review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible goodwill module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
