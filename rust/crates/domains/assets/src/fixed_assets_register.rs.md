# fixed_assets_register.rs design contract

## As built, 2026-12-27

This section describes the current code for the points listed. Everything below it is the earlier design and review history.

| Rule | Where it is tested |
| --- | --- |
| One charge per asset and month, however many charges the Book holds. The check reads that asset's charges, not the first 1,000 of the Book | No test holds more than 1,000 charges; the single-charge rule is tested in Automation Hands |
| A charge and the asset's new value are written together or not at all. A disposal and its record too | `a_charge_that_cannot_be_recorded_leaves_the_asset_as_it_was` |
| Charges made at the same moment take each month once | `many_charges_at_once_take_each_month_once` |
| The summary adds up every asset. The list itself still shows 1,000 at most | `the_summary_adds_up_to_the_last_asset` |
| A depreciation rate that cannot be read is an error; the rate from the asset's life was used before | Not tested in this file; `amount_on` itself is tested in the database part |
| Amounts are read and changed in the money the Book keeps now | `an_asset_goes_on_in_the_new_money_and_an_old_month_is_posted_in_the_old` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Batch 059 implementation handoff reconciliation.** The legacy disposed label can arise from depreciation or explicit disposal; do not auto-migrate it into qualified retirement. See [operation contracts](../../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-041 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/fixed_assets_register.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Assign immutable scoped asset IDs, revisioned status and exact cut; approved purchase/accounts references remain external.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetRegisterRevisionConflict prevents stale mutations. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-041-A1

Two updates contend for same revision; all historical views retain prior exact values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Commissioning is separate from receiving asset

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `412cb17867ac492d0aae6d1ad4b632494d1c0d81`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets register with Accounting interpretation

**Typed input and preconditions:** AssetId, receipt/acquisition refs, CostBasisRevision, InServiceDecision and expected revision; pinned stores cost and accumulated depreciation/NBV..

**Required result:** Retain purchase receipt and commissioning independently, opening depreciation only after supported activation evidence.

**Failure/no-effect boundary:** Invoice alone does not commission asset or prove posting.

**Acceptance cases (NotRun):**

- B114-18-A: Eligible approved receipt plus separately evidenced commissioning links once.
- B114-18-B: Conflict on same capitalization identity preserves original basis and schedules.


## Depreciation period admission and residual state

### Ownership

This file owns register-side depreciation effect identity per asset and period.

### Does not own

This file does not own depreciation math policy, disposal, recognition or posting.

### Invariants

Legacy depreciate checks existing rows before adding a period. Qualified application guards uniqueness against concurrent admission and calculates from the pinned approved schedule; adopted residual is not a retirement or disposal. A schedule correction creates a separate evidence revision and may not edit closed periods in place.

### Integration

~~~text
Approved schedule and scoped asset revision
   ↓
Depreciation period admission and residual state
   ↓
Asset history and Accounting intake
~~~

### Scalability

Scan history by asset and frozen date; eligibility must not depend on searching only the latest 1000 rows.

### Determinism

Asset/component, period and governing schedule revision key each repeat and correction.

### Resource safety

Use exact values and a guarded write with original-operation recovery after a missing acknowledgement.

### Errors

AlreadyApplied, ScheduleRevisionChanged, AssetStateUnknown.

### Serialization

Asset ID, period, prior value, residual, exact depreciation effect and distinct external receipts.

### Testing

**Proposed; NotRun.** USD 1,000 cost reaches scheduled USD 100 residual. Competing final-period applications produce one effect. Status stays active without separately authorized retirement.
