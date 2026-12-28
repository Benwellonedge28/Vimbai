# depreciation.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How the cost of an asset is spread over the years it is used. One set of rules answers for one asset (`depreciation-method`), for several (`depreciation`) and
for the short question of the live calculator. The monthly charge in the books is the register's, in `fixed_assets_register.rs`.

| Rule | Where it is tested |
| --- | --- |
| The same amount every year, down to what the asset will be sold for | `straight_line_ends_at_what_the_asset_will_be_sold_for` |
| The lines are in whole cents and add up | `the_lines_add_up_to_the_cent` |
| A declining charge is twice the straight share of what is left, so it gets smaller every year. Until 2026-12-27 the first year's charge was repeated, up to twice the cost | `a_declining_charge_gets_smaller_every_year`, `several_assets_never_take_more_than_they_cost` |
| It stops at what the asset will be sold for | `a_declining_charge_stops_at_what_the_asset_will_be_sold_for` |
| The sum of the years takes the most first | `the_sum_of_the_years_takes_the_most_first` |
| A name that is not a method is refused | `a_name_that_is_not_a_method_is_refused` |
| A life outside 1 to 1,200 years, an amount below zero or a salvage value above the cost is refused | `a_life_or_an_amount_that_cannot_be_is_refused` |
| An asset whose life has ended takes nothing | `an_asset_whose_life_has_ended_takes_nothing` |
| Every digit is kept | `a_long_amount_keeps_every_digit` |

**Contract:** TRUST8-037 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/depreciation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind scope, effective dates, method and qualified schedule result; measured depreciation does not imply disposal or posting.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetDepreciationRevisionStale prevents accepted schedule change. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-037-A1

Fully depreciated in-use asset stays active and eligible for non-financial asset actions. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Calculate candidate without asserting recognition

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `920d434da9f168c40cdbff9664c18357854f1f61`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets pure depreciation calculator

**Typed input and preconditions:** Method/version, exact cost/residual, useful life and independently eligible service interval; pinned batch method returns calculation..

**Required result:** Output deterministic candidate; attach recognition only through owner authorization at declared period.

**Failure/no-effect boundary:** Unknown service start blocks qualified recognition independently of legacy preview.

**Acceptance cases (NotRun):**

- B114-20-A: Complete identified basis computes reproducible result with no posting.
- B114-20-B: Supplier invoice lacking commissioning cannot qualify DepreciationStarted.


## Qualified depreciation basis stops at approved residual

### Ownership

This file owns pure exact schedule validation and proposal.

### Does not own

This file does not own retiring assets or accounting posting.

### Invariants

Legacy uses nonpositive life fallback and floating display. Qualified schedule needs approved useful life, cost, residual and method edition. At verified residual stop additional eligible charge without inferring physical retirement.

### Integration

~~~text
Approved component schedule evidence
   ↓
Qualified depreciation basis stops at approved residual
   ↓
Asset and accounting intake
~~~

### Scalability

Page potentially long schedule and check eligible periods.

### Determinism

Pin method/basis revisions and exact amounts.

### Resource safety

No float as authoritative basis or state change.

### Errors

LifeUnqualified, ResidualBasisMismatch, MethodUnknown.

### Serialization

Asset/method IDs, period and exact before/charge/residual.

### Testing

**Proposed; NotRun.** USD1000 cost and USD100 residual cannot depreciate below 100; asset remains active unless separately retired.


## Reconciled future split — documentation only (NotRun)

Pinned active flat source `rust/crates/domains/assets/src/depreciation.rs` remains sole present module. No source relocation or parallel module is authorized. Preserve existing exports and all predecessor bytes.

Exact plan: [rust/crates/domains/assets/ASSETS-DESIGN.md:341](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/assets/ASSETS-DESIGN.md#L341).

Keep reported depreciation schedule, explicit residual basis, estimate changes, and accumulated amount references distinct.

Exact verified immediate companions: `rust/crates/domains/assets/src/depreciation/accumulated.rs.md`, `rust/crates/domains/assets/src/depreciation/cessation.rs.md`, `rust/crates/domains/assets/src/depreciation/commencement.rs.md`, `rust/crates/domains/assets/src/depreciation/corrections.rs.md`, `rust/crates/domains/assets/src/depreciation/depreciable_amount.rs.md`, `rust/crates/domains/assets/src/depreciation/engine.rs.md`, `rust/crates/domains/assets/src/depreciation/estimate_changes.rs.md`, `rust/crates/domains/assets/src/depreciation/method_selection.rs.md`, `rust/crates/domains/assets/src/depreciation/methods/mod.rs.md`, `rust/crates/domains/assets/src/depreciation/partial_period.rs.md`, `rust/crates/domains/assets/src/depreciation/residual_value.rs.md`, `rust/crates/domains/assets/src/depreciation/rounding_reconciliation.rs.md`, `rust/crates/domains/assets/src/depreciation/schedules/mod.rs.md`, `rust/crates/domains/assets/src/depreciation/useful_life.rs.md`.

Original acceptance trace: `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#a02`. Proposed isolated acceptance (NotRun): Two mock equipment schedules share current-period amount but different partial-period cut and revised residual metadata. Reader preserves both without silently substituting an earlier schedule.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the depreciation module surface contract for Assets `depreciation`. The planned target `src/depreciation/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 341.

### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

### Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `accumulated.rs`, `cessation.rs`, `commencement.rs`, `corrections.rs`, `depreciable_amount.rs`, `engine.rs`, `estimate_changes.rs`, `method_selection.rs`, `methods/`, `partial_period.rs`, `residual_value.rs`, `rounding_reconciliation.rs`, `schedules/`, `useful_life.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](depreciation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified cost and versioned measurement inputs
   ↓
depreciation module surface
   ↓
asset measurement and Accounting review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible depreciation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
