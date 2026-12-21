# lib.rs design contract

**Contract:** TRUST6-116 · **Owner lane:** Ledger Services · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose consumer-independent account routing, entry references, diagnostic and state services. Do not create another validator or durable posting owner.

## Boundary and compatibility

Services remains consumer-independent. It supplies scoped routing, diagnostic and orchestration services without replacing the Ledger Core rules or owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PostingEvidenceUnavailable cannot imply commit. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-116-A1

Equivalent requests from two different consumers return same scoped outcome, neither acquires privileged shortcut. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Kernel surface keeps integrity authority at Ledger Core

### Ownership

This file owns Consumer-independent service seams.

### Does not own

This file does not own Domain semantics, money transfer or duplicate validation authority.

### Invariants

Keep Ledger Services facade separate from durable integrity authority; independent original owner proof required before consumer claims effective posting.

### Integration

~~~text
Scoped owner and entry intent
   ↓
Kernel surface keeps integrity authority at Ledger Core
   ↓
Ledger service consumers
~~~

### Scalability

Bound scoped lookups and preserve cursor coverage.

### Determinism

Pin target entry and generation.

### Resource safety

No duplicate writers.

### Errors

UnverifiedOwner, OutcomeUnknown.

### Serialization

Service receipt reference and independently qualified outcome.

### Testing

**Proposed; NotRun.** Configured backend must prove original entry IDs, not only equal totals.
