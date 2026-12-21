# audit_compliance_http.rs design contract

**Contract:** TRUST9-004 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/audit_compliance_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind compliance policy edition and owner decision separately from audit fact.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AuditLogNotComplianceApproval if required rule omitted. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-004-A1

Rule changes after preview: old response cannot authorize current effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Audit compliance http compatibility fixture

### Ownership

This file owns the existing audit compliance http compatibility assertion and a distinct qualification contrast. Retain the existing compatibility behavior at pinned source line 109.

### Does not own

This file does not own production service behavior, source-of-truth writes, or deployment approval.

### Invariants

The existing scoped fixture expresses this compatibility expectation: “another books event is missing.” Keep its native expected shape and comparison baseline separate from any new qualified owner result.

### Integration

~~~text
Pinned synthetic fixture with explicit owner evidence status
   ↓
Audit compliance http compatibility fixture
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

**Proposed; NotRun.** Retain the original “another books event is missing” case. At the same pinned fixture cut, contrast a known empty outcome with a missing owner reply and record which one is actually observed. A missing reply does not become zero or verified completeness.
