# main.rs design contract

**Contract:** TRUST9-025 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/local-runtime/src/main.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Start only exact approved local scope and storage profile, keep remote availability independent.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LocalRuntimeProfileUnqualified cannot silently switch to hosted/demo. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-025-A1

Network disconnected with qualified local base runs bounded local capabilities; weak base refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Local process readiness versus restored Book availability

### Ownership

This file owns runtime launch diagnostics and readiness of its owner store.

### Does not own

This file does not own introducing Book grants, performing sync or settling a ledger effect.

### Invariants

Legacy runtime binds and logs listening before local router construction. Qualified readiness requires the configured data directory's identified owner store, schema and restore state; don't equate port open with Book ready. A staged or partial restored directory stays staged/unavailable and never silently becomes a blank replacement.

### Integration

~~~text
Local runtime profile, data directory and verified store evidence
   ↓
Local process readiness versus restored Book availability
   ↓
App readiness and authorized Book entry
~~~

### Scalability

Use asynchronous startup checks, bounded waits and explicitly staged work without a synthetic empty success.

### Determinism

Bind requested profile and exact store identity to this process generation; keep readiness tied to its verified checkpoint.

### Resource safety

Retain restored input artifacts, avoid secret-bearing diagnostics and never activate write ownership from a directory alone.

### Errors

StoreUnavailable, RestoreStaged, RuntimeNotReady.

### Serialization

Runtime profile, generation and safe owner-store status, readiness reason and optional checkpoint.

### Testing

**Proposed; NotRun.** Restored directory opens without a qualified store: listener is up yet Book remains staged and no empty Book is created.
