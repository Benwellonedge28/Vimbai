# lib.rs design contract

**Contract:** TRUST8-126 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/admin/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Coordinate admin interfaces without issuing privilege or substituting owner effects.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AdminOwnerUnavailable blocks rather than fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-126-A1

Unplug authority; zero protected dispatch. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Admin crate local status boundary

### Ownership

This file owns Preserve the public admin module and keep descriptive administrative state separate from durable effects.

### Does not own

This file does not own Changing features, scheduling work, dispatch, privileges or external operations.

### Invariants

The checked root exports admin. A local administrative read only presents the stated revision and observed status; catalogued does not mean enabled or applied.

### Integration

~~~text
Pinned administrative metadata view
   ↓
Admin crate local status boundary
   ↓
Internal administrative status consumer
~~~

### Scalability

Use scoped bounded lists with observable incomplete coverage.

### Determinism

Sort by stable scoped identifier and retained revision, not by last arrival.

### Resource safety

Return local metadata only and release resource budget on cancellation.

### Errors

Report unknown classification clearly without assuming a current outcome.

### Serialization

Keep existing public module name and separate legacy labels from new qualified status fields.

### Testing

**Proposed; NotRun.** Compare an inert catalogue reference with an independently qualified observation without taking administrative action.
