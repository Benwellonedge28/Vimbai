# bank_reconciliation_http.rs design contract

**Contract:** TRUST8-018 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/bank_reconciliation_http.rs). Pinned source sampled (bae2bd9a9b731c5a15a6516c37ecbfc82c605f6e). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Exercise exact revision review and owner-verified resolution, prevent stale statement effects.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReconciliationHttpRegression if stale reviewer or version settles. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-018-A1

Change statement after review, stale apply fails, new qualified resolution occurs once. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Reconciliation difference proof stays separate from disposition

### Ownership

This file owns Own the isolated HTTP response contract for the existing balance difference fixture, not generation of real adjustments.

### Does not own

This file does not own independent provider settlement, cash updates, Ledger posting or authority decisions.

### Invariants

Existing fixture shows two matched movements, statement-only charge, book-only cheque, book balance 1225.000000, difference 62.500000, unexplained zero and agrees true. Arithmetic agreement does not make the two unmatched observations postable or settled; each remains named and separately typed.

### Integration

~~~text
Frozen MemoryGraph Book scenario and exact statement input
   ↓
Reconciliation difference proof stays separate from disposition
   ↓
Bank reconciliation response readers
~~~

### Scalability

Use the fixed three input lines and compact typed response; no live statement or provider

### Determinism

Pin source fixture date and exact decimal strings; compare IDs and signs, not list order

### Resource safety

Synthetic graph and local in-memory route harness only

### Errors

Distinguish explained zero from no discrepancy rows and missing coverage; absent owner proof cannot qualify adjustment

### Serialization

Preserve exact decimal string scale and original fields; keep computed comparison distinct from optional owner receipt

### Testing

**Proposed; NotRun.** Alongside the anchored scenario, assert the existing two unmatched records remain addressable by source after agreeing balances, and no returned row claims journal or settlement authorization. Synthetic NotRun.
