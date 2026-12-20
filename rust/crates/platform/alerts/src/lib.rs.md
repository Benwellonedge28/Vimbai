# lib.rs design contract

**Contract:** TRUST8-128 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/alerts/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose scoped alert lifecycle without treating severity or payload as effect authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AlertRouteUnqualified cannot trigger remediation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-128-A1

Equal alert IDs in two scopes do not cross-disclose. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Alerts crate module and comparable read context

### Ownership

This file owns Keep the public alerts module stable and retain scope as part of the informational alert read key.

### Does not own

This file does not own Generating notices, dispatch, policy authority, device use or underlying business effects.

### Invariants

The checked crate root exports alerts. Proposed: two alert records with the same display ID in different Books remain distinct; status lookup must not cross-associate them.

### Integration

~~~text
Scoped alert identifiers and existing qualified status
   ↓
Alerts crate module and comparable read context
   ↓
Internal read-only alert summary
~~~

### Scalability

Page by stable Book plus alert keys under caller budgets.

### Determinism

Fix scope and source edition before comparing equal display IDs.

### Resource safety

Resolve only opaque synthetic metadata, not message bodies; respect cancellation and resource budgets.

### Errors

Missing qualified record or ambiguous foreign reference must not produce a matching status.

### Serialization

Retain legacy module name and independent typed Book context and status state.

### Testing

**Proposed; NotRun.** Give two synthetic Books the same display alert ID; each scoped lookup sees only its own original metadata and no notice is generated.
