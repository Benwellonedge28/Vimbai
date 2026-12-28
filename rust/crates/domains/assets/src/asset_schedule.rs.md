# asset_schedule.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The schedule of assets and its totals.

| Rule | Where it is tested |
| --- | --- |
| The totals add up every asset | Not tested in this file; the reading itself is tested in the database part |
| Amounts are read and changed in the money the Book keeps now | `an_asset_goes_on_in_the_new_money_and_an_old_month_is_posted_in_the_old` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST8-035 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/asset_schedule.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin exact asset cut and approved accounting policies before constructing schedule; preserve chart linkage provenance.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetScheduleCoverageIncomplete blocks certified reporting. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-035-A1

One required asset revision unavailable; scheduler reports coverage incomplete rather than zero. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep historical schedule and regenerated view separate

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fa28fd538c7431d0f9c9e05f1f7c95272f8ca24f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Asset reporting

**Typed input and preconditions:** ScheduleId, historic RegisterCut, requested mode and origin; pinned compatibility latest path regenerates/persists from register and carries aliases..

**Required result:** Keep legacy shape; protected immutable read observes original issued schedule, explicit generation creates new revision.

**Failure/no-effect boundary:** No read-only claim for legacy regeneration, or rewriting historical output.

**Acceptance cases (NotRun):**

- B114-19-A: Historic read returns original cut and aliases with no writes on protected path.
- B114-19-B: Explicit new generation attaches successor only under new scope/evidence.


## Schedule cutover verifies exact asset/component receipts

### Ownership

This file owns verified projection and cross-edition component relationships.

### Does not own

This file does not own mutating assets or posting from balanced totals.

### Invariants

Legacy bounded list aggregates on supplied as-of label. Qualified snapshot verifies all source and candidate stable component associations at accepted cut. Matched aggregate hides swapped receipts; leave candidate blocked and preserve old route.

### Integration

~~~text
Pinned asset cut and source receipts
   ↓
Schedule cutover verifies exact asset/component receipts
   ↓
Reporting and migration gate
~~~

### Scalability

Page directed exact component relationships.

### Determinism

Freeze source/target mapping and scope.

### Resource safety

Isolate new state until qualified.

### Errors

ComponentLinkMismatch, CoverageIncomplete, CutUnavailable.

### Serialization

Component/source receipt IDs and exact valuation/coverage.

### Testing

**Proposed; NotRun.** Equal-valued items with swapped IDs fail cutover.
