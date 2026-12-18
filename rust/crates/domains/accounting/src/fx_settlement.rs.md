# fx_settlement.rs design contract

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
