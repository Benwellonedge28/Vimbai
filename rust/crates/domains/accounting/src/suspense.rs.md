# suspense.rs design contract

**Contract:** TRUST6-038 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/suspense.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Prepare governed exact reclassification proposal with source item revision and reason; preserve original movement and delegate posting.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SuspenseReclassificationStale prevents conflicting resolution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-038-A1

Second proposal at same original revision loses after first confirmed effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Linked partial suspense clearance

### Ownership

This file owns qualified application of a clearing to a specific suspense item.

### Does not own

This file does not own choosing a destination silently, paying funds, or owning posting receipts.

### Invariants

Legacy clear_suspense creates a journal and can synthesize a human reference from date/account/amount. Qualified clearance binds a stable original suspense item, expected available amount and approved account. Same amount/date can refer to distinct items; only matched Ledger Services receipt changes outstanding. Competing clears cannot exceed remaining value.

### Integration

~~~text
Original suspense item and authorized correction
   ↓
Linked partial suspense clearance
   ↓
Reconciliation and ledger-confirmed balances
~~~

### Scalability

Stream items and evidence by frozen cutoff; missing readback must not shrink an unresolved balance.

### Determinism

Pin line/item IDs and original effect, not caption or date, across retry.

### Resource safety

Use exact arithmetic and guarded amount admission; keep prior cleared amounts immutable when reversing.

### Errors

ClearanceExceedsRemaining, ReceiptUnresolved, SuspenseScopeMismatch.

### Serialization

Item and approved destination IDs, original effect, exact cleared and residual Money, receipt and cutoff.

### Testing

**Proposed; NotRun.** USD 100 item and USD 60 authorized clear remain USD 100 until posting verification, then USD 40. Replay cannot clear twice; another same-date item is independent.
