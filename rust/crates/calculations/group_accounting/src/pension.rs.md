# Defined benefit roll-forward

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One year of a pension plan: what is promised, what is saved for it, and the difference. Exact decimals, answered as text with two decimal places. `remeasurements` is a loss when it is above zero.

| Rule | Where it is tested |
| --- | --- |
| The year's movements | `pension_roll_forward_matches_the_service` |
| A return above the expected one takes from the loss. Before 2026-12-26 it was added to it | `pension_roll_forward_matches_the_service` |
| A return of zero is a real one. When none is sent the expected one is used and `actual_return_missing` says so | `a_return_of_nothing_is_not_a_return_nobody_sent` |
| A surplus is an asset and never a negative liability | `a_surplus_is_reported_as_an_asset_never_a_negative_liability` |

Pinned source: [rust/crates/calculations/group_accounting/src/pension.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/pension.rs). Git blob `b03543be8342abcd634ebbce9022edd702a20291`.

**Observed at the pin.** calculate rolls obligations/assets and uses expected return when actual zero; computes interest and remeasurement and nonnegative asset/liability split.

**Implementation and preservation contract.** Keep exact legacy fallback and separate qualified measured-zero case in new design.

**Acceptance and floor.** Expected30, actual0 reproduces actual30 case; surplus only asset and deficit only liability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Keep plan benefits distinct from employer payment

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b03543be8342abcd634ebbce9022edd702a20291`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Group calculation owner

**Typed input and preconditions:** Scoped valuation cut, qualified instrument/timeline and input amounts; pinned floating model for defined benefit and assets..

**Required result:** Return separate modeled movements for obligation and plan assets; preserve effective cut and declared method.

**Failure/no-effect boundary:** Never count benefit paid from plan as fresh employer payroll or actual cash without independent evidence.

**Acceptance cases (NotRun):**

- B115-15-A: Modeled plan-paid benefit adjusts specified obligation and asset components only once.
- B115-15-B: Mixed valuation cuts reject qualification; legacy model remains available with its basis.


## Pension compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of pension. The pinned source anchor is `rust/crates/calculations/group_accounting/src/pension.rs`, line 9. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. calculate rolls obligations/assets and uses expected return when actual zero; computes interest and remeasurement and nonnegative asset/liability split. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Pension compatibility and qualified results
   ↓
Scoped pension compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Expected30, actual0 reproduces actual30 case; surplus only asset and deficit only liability. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
