# protected_reconciliation.rs design contract

**Contract:** TRUST7-019 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/protected_reconciliation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind matches to exact source statement and ledger revisions plus scoped approval; persistence owns no semantic matching.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReconciliationProofStale prohibits setting reconciled. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-019-A1

Correct statement after preview, then attempt apply: preserve prior evidence and refuse stale transition. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciliation replay retains exact statement identity

### Ownership

This file owns validation of the recorded statement binding and scoped reconciliation response.

### Does not own

This file does not own bank settlement, source statement approval or financial posting.

### Invariants

Existing record and replay checks bind bank account, statement date and balance, and the replay joins the exact recorded result to the receipt. Equal totals do not permit substitution of a different statement account or owner.

### Integration

~~~text
Protected reconciliation command and independent statement evidence
   ↓
Reconciliation replay retains exact statement identity
   ↓
Scoped reconciliation receipt reader
~~~

### Scalability

Keep response size within the selected byte budget; a caller narrows a subsequent request rather than truncating a receipt-bound result.

### Determinism

Preserve exact source scope, statement date, account number, and amount text; deterministic object order must not remove line provenance.

### Resource safety

Reject mismatched bindings before staging; do not fall back to querying an equivalent bank account, and do not reveal the foreign account on error.

### Errors

Separate evidence changed from an oversized response and provider read failure.

### Serialization

Preserve exact statement balance text and account/date identifiers separately from the durable operation result ID.

### Testing

Proposed; NotRun. Present the same exact amount and date with a different bank account on replay. Refuse, leave original result untouched and emit no rewrite. Repeat with the correct account but a different Book scope.

Provenance: pinned owner source, line 47; original design case `rust/crates/adapters/database/DATABASE-CUTOVER-ACCEPTANCE-107.md#DB107-11`.
