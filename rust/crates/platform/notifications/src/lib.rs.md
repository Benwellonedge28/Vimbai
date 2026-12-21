# lib.rs design contract

**Contract:** TRUST6-126 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/notifications/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate channel configuration, composition and sending; no implicit fallback channel.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NotificationChannelUnsupported emits no send. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-126-A1

Disabled SMS request does not trigger email or report delivered. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Notification legacy status contract

### Ownership

This file owns Keep the public notifications module and its status read-model boundary stable.

### Does not own

This file does not own Sending, recipient discovery, channel selection, access decisions, provider calls, or new execution.

### Invariants

The checked root exposes notifications. Preserve a historical sent label without claiming a separately verified external delivery or sharing another recipient’s evidence.

### Integration

~~~text
Qualified historical receipt class and original scoped inbox record
   ↓
Notification legacy status contract
   ↓
Internal status projection
~~~

### Scalability

Use scoped bounded pages and preserve an explicit end-of-list marker.

### Determinism

Pin original recipient copy, edition, and outcome evidence; status sorting cannot qualify delivery.

### Resource safety

Project only the minimal local status data; do not load a payload or send anything.

### Errors

Differentiate absent source record, unsupported legacy status, and unverified delivery.

### Serialization

Preserve the historical label and use independent source/outcome fields and stable local IDs.

### Testing

**Proposed; NotRun.** Load synthetic legacy sent and evidence-backed delivery side by side; only the latter qualifies under the owner classification. Keep the former unchanged in history.
