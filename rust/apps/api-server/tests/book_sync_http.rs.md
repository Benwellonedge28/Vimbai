# book_sync_http.rs design contract

**Contract:** TRUST8-019 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/book_sync_http.rs). Pinned source sampled (5df4cdad7426e7280423f51877249388ce275320). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Check staged and authoritative transitions under correct Book mappings, current scope and original receipt.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookSyncHttpIsolationRegression if local ack or foreign ID applies. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-019-A1

Same local ID in different Books; only independently admitted one moves. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Book sync http compatibility fixture

### Ownership

This file owns the existing book sync http compatibility assertion and a distinct qualification contrast. Retain the existing compatibility behavior at pinned source line 110.

### Does not own

This file does not own production service behavior, source-of-truth writes, or deployment approval.

### Invariants

The existing scoped fixture expresses this compatibility expectation: “a book that has just been opened already has the clock work done for it.” Keep its native expected shape and comparison baseline separate from any new qualified owner result.

### Integration

~~~text
Pinned synthetic fixture with explicit owner evidence status
   ↓
Book sync http compatibility fixture
   ↓
Compatibility assertion and readiness review
~~~

### Scalability

No product limit is inferred from fixture size. Isolate the cases and report incomplete setup.

### Determinism

Freeze original fixture input, scope, expected shape and cutoff; schedule does not change comparison.

### Resource safety

Use isolated mock or local fixture data, bound I/O and do not execute provider effects.

### Errors

Distinguish incompatible fixture, missing owner data, comparison failure and NotRun.

### Serialization

Retain source fixture field identity and existing wire shape; no new production wire contract.

### Testing

**Proposed; NotRun.** Retain the original “a book that has just been opened already has the clock work done for it” case. Repeat the same pinned fixture against the compatible reader with an unavailable independent source; do not conflate a compatible response shape with qualified data completeness.
