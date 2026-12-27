# fx_settlement.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A part payment clears its share, rounded to the places of the Book's currency, and the money received is rounded to them too. The share itself is tested for yen and dinars in `fx_balances.rs`; the tests in this file use two places.

**Contract:** TRUST6-032 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_settlement.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact booked amount, actual amount, approved rates and outstanding item revision, preserving realized difference evidence.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SettlementAllocationConflict prevents stale oversettlement. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-032-A1

Concurrent partial settlement fences a stale proposal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Bind realized vendor FX to qualified settlement

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c68fd16c731f9fb9084ce776e5283556419a0714`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting and Ledger Services

**Typed input and preconditions:** Original carrying per applied native slice, measured Book cash, amount/currency, owner journal and period; pinned settlement is side-aware with separate exact difference..

**Required result:** Calculate signed payable difference separately and post result once when actually qualified. Retain partial allocations and remaining native amount.

**Failure/no-effect boundary:** No recompute of original principal from today and no effect from bank observation alone.

**Acceptance cases (NotRun):**

- B114-15-A: Eligible full payable carried120 and actual Book cash110 yields gain10 once under fixture policy.
- B114-15-B: Observation110 without application and owner receipt does not settle or realize FX.


## Partial foreign settlement consumes original carrying basis

### Ownership

This file owns realized FX difference and remaining carrying amount for a qualified application.

### Does not own

This file does not own currency-market data ownership, fund transfers or recalculating prior historic postings.

### Invariants

Legacy settle_foreign consumes caller carried and received values. Qualified settlement allocates carrying value only of the quantity applied, from the original document basis or most recent approved remeasurement as applicable. Confirm rate direction, settlement date, currency and outstanding units. Fees and realized difference remain distinct. Replay cannot reduce document units twice.

### Integration

~~~text
Qualified applied foreign quantity and pinned original carrying basis
   ↓
Partial foreign settlement consumes original carrying basis
   ↓
Accounting FX view and Ledger Services intake
~~~

### Scalability

Process partial allocations per document and residual lot across bounded pages.

### Determinism

Freeze carrying revision and received currency/date/cut, and bind the exact original application.

### Resource safety

Use Common exact arithmetic with documented residual rules and guarded allocation.

### Errors

QuantityExceedsOutstanding, RateEvidenceMissing, CarryingBasisChanged.

### Serialization

Document/application IDs, currency pair, applied and remaining units, carrying/settlement values, gain/loss and owner receipt.

### Testing

**Proposed; NotRun.** EUR 100 carried as USD 110 settles EUR 40 for USD 48; consume USD 44, record USD 4 gain for receivable and retain EUR 60/USD 66 without double application.

## Part payments, as built on 2026-12-26

`settlement_figures` accepts `units_already_paid` and takes the carrying value a payment clears from `fx_balances::cleared_by`. Covered by unit tests in the Rust file.
