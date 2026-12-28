# fixed_assets.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A report on a list of assets.

| Rule | Where it is tested |
| --- | --- |
| Cost, book value, kinds and the plan for spending | `a_report_on_three_assets` |
| An asset that is written off takes nothing more | `an_asset_that_is_written_off_takes_nothing` |
| Each asset goes by its own method. `sum_of_years` is refused here, because its next year depends on the age | `each_asset_goes_by_its_own_method` |
| Every asset has a line; only ten had one until 2026-12-27 | `every_asset_has_a_line` |
| Above 70 percent written off asks for a plan | `mostly_written_off_asks_for_a_plan` |
| A list without any cost is refused | `a_list_without_any_cost_is_refused` |

**Contract:** TRUST8-040 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/fixed_assets.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track stable asset life state and exact owner record. Maintenance condition and depreciation eligibility do not activate, transfer or dispose by themselves.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetLifecycleConflict blocks unsupported transition. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-040-A1

Maintenance mark completed does not change asset ownership or disposal status. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Disclose incomplete schedule and estimate assumptions

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `24461c96367c5bdbf3e04c5a68dc5b119ccdb51d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets analysis, not procurement

**Typed input and preconditions:** BookScope, AssetRegisterCut and AnalysisProfile; pinned analysis summary covers register but schedule first ten and replacement estimate assumptions..

**Required result:** Preserve compatibility; qualified view marks scoped coverage and modeled amounts separately from acquired assets.

**Failure/no-effect boundary:** Estimate is not procurement decision, physical condition or replacement receipt.

**Acceptance cases (NotRun):**

- B114-17-A: 11-asset fixture keeps 11 in summary, with 10 legacy-schedule entries explicitly labeled partial.
- B114-17-B: Unknown/zero qualified basis does not infer zero procurement need.


## Reconciled implementation contract: Fixed-asset schedule coverage

### Ownership

This file owns Fixed-asset schedule coverage as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy schedule deliberately limits displayed rows via SCHEDULE_CAP. Keep the existing display but mark it partial, and qualify full reporting only from an authorized pinned complete stream.

### Integration

~~~text
Assets owner evidence
   ↓
Fixed-asset schedule coverage
   ↓
Fixed-asset schedule coverage consumer with a pinned Book scope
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

**Proposed; NotRun.** Eleven assets produce ten legacy schedule rows; full report must account for eleven IDs or remain partial. Asset at residual is not sold, retired or posted.


## Canonical flat-root reconciliation (NotRun)

Pinned owner design: [ASSETS-DESIGN.md](../ASSETS-DESIGN.md) line 438.

The current flat module remains canonical. The planned child set is a future classification descriptor design only: asset identity and descriptive category must not imply physical custody, title, use or acquisition.

Complete direct planned children (documentation only): `property.rs`, `land.rs`, `buildings.rs`, `plant.rs`, `machinery.rs`, `equipment.rs`, `vehicles.rs`, `furniture.rs`, `analysis.rs`. No nested Rust root is added.

Proposed acceptance (NotRun): Two synthetic register descriptors have stable Asset-A and Asset-B IDs and share display serial DEMO-7, with distinct descriptive classes equipment and furniture. Keep both classifications and identifiers intact; neither record constitutes title, custody, or transfer evidence.

### Original planned module requirements (future, NotRun)

#### Ownership

This file owns the fixed assets module surface contract for Assets `fixed_assets`. The planned target `src/fixed_assets/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 438.

#### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

#### Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `analysis.rs`, `buildings.rs`, `equipment.rs`, `furniture.rs`, `land.rs`, `machinery.rs`, `plant.rs`, `property.rs`, `vehicles.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](fixed_assets.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

#### Integration

```text
authorized asset purchase or ownership evidence
   ↓
fixed assets module surface
   ↓
asset register and measurement intake
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

#### Scalability

No semantic limit is imposed on eligible fixed assets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

#### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

#### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

#### Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

#### Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

#### Testing

Apply [A01](../ASSETS-ACCEPTANCE-171.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
