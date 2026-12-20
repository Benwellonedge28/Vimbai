# depreciation.rs design contract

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
