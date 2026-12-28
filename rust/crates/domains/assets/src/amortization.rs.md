# amortization.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How the cost of a licence or a patent is spread over the years it is used.

| Rule | Where it is tested |
| --- | --- |
| The same amount every year, and the years that are left | `the_same_amount_every_year` |
| A part of what is left on the books, by a rate from 0 to 1 | `a_part_of_what_is_left` |
| Nothing is taken below the residual value | `nothing_is_taken_below_the_residual_value` |
| A life of 0 has no end and takes nothing | `a_life_without_an_end_takes_nothing` |
| The life or the rate the method needs has to be sent; an unknown method is refused | `what_the_method_needs_has_to_be_sent` |

**Contract:** TRUST8-034 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/amortization.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use admitted intangible asset facts and qualified schedule method, keeping carry basis and period edition exact; output proposal not posting.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AmortizationScheduleUnqualified blocks stale charge. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-034-A1

Useful-life amendment after plan generation fences previous proposal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Intangible amortization precision and residual exception

### Ownership

This file owns An administrative schedule with exact cost, residual, balance, period and method evidence.

### Does not own

This file does not own Ownership, disposal, method approval or durable posting.

### Invariants

Pinned amortization uses decimal arithmetic, displays lossy float fields and does not floor net book value. Keep historical API output as a compatibility projection; the qualified schedule must distinguish a pre-existing residual breach from a recognized charge.

### Integration

~~~text
Intangible policy and scoped amount evidence producer
   ↓
Intangible amortization precision and residual exception
   ↓
Asset schedule and Accounting evidence reader
~~~

### Scalability

Stream scheduled items under row/byte budgets with no unmarked truncation

### Determinism

Preserve method edition, exact inputs and stable order

### Resource safety

Pre-validate closed period, missing method and inconsistent residual before any protected use

### Errors

MissingMethod, InvalidBasis, ExistingResidualBreach or ResourceLimit without ledger or asset release effect

### Serialization

Serialize exact amount and currency alongside reference and historical display coverage

### Testing

**Proposed; NotRun.** Cost USD100, residual USD10, useful life 5 and accumulated USD90 yields legacy annual charge USD18 and displayed NBV −USD8; qualified evidence identifies residual breach and does not create recognized expense.


## Reconciled future split — documentation only (NotRun)

Pinned active flat source `rust/crates/domains/assets/src/amortization.rs` remains sole present module. No source relocation or parallel module is authorized. Preserve existing exports and all predecessor bytes.

Exact plan: [rust/crates/domains/assets/ASSETS-DESIGN.md:372](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/assets/ASSETS-DESIGN.md#L372).

Keep supplied finite-life schedule, basis, residual, commencement and cessation edition independent of Accounting recognition.

Exact verified immediate companions: `rust/crates/domains/assets/src/amortization/cessation.rs.md`, `rust/crates/domains/assets/src/amortization/commencement.rs.md`, `rust/crates/domains/assets/src/amortization/engine.rs.md`, `rust/crates/domains/assets/src/amortization/estimate_changes.rs.md`, `rust/crates/domains/assets/src/amortization/finite_life.rs.md`, `rust/crates/domains/assets/src/amortization/indefinite_life.rs.md`, `rust/crates/domains/assets/src/amortization/methods/mod.rs.md`, `rust/crates/domains/assets/src/amortization/residual_value.rs.md`, `rust/crates/domains/assets/src/amortization/schedules/mod.rs.md`.

Original acceptance trace: `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#a02`. Proposed isolated acceptance (NotRun): Two fictional intangible schedule descriptors report equal monthly values; one cites a revised useful life and the other stale commencement edition. Reader preserves distinct basis/revisions and cannot post.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the amortization module surface contract for Assets `amortization`. The planned target `src/amortization/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 372.

### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

### Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `cessation.rs`, `commencement.rs`, `engine.rs`, `estimate_changes.rs`, `finite_life.rs`, `indefinite_life.rs`, `methods/`, `residual_value.rs`, `schedules/`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](amortization.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified cost and versioned measurement inputs
   ↓
amortization module surface
   ↓
asset measurement and Accounting review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible amortization module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
