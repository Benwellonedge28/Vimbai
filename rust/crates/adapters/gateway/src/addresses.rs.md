# addresses.rs design contract

**Contract:** TRUST12-001 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/gateway/src/addresses.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve qualified method/address against published route profile; recognize explicit public routes separately from authentication.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GatewayAddressUnqualified stops privileged fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST12-001-A1

Wrong method on public alias cannot invoke protected handler. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Declared mounts and runnable profile entries

### Ownership

This file owns manifest ownership resolution and profile availability classification.

### Does not own

This file does not own routing authorization, backend health authority or owner mutation.

### Invariants

Legacy mounts resolve longest whole segment and split served/unserved profile lists. A qualified route record uses declared mount plus local handler registration and current profile edition; missing owner handler must not route through an adjacent prefix. Unserved and unready are distinct and should not imply a proxy fallback.

### Integration

~~~text
Compiled route manifest and active profile/handler inventory
   ↓
Declared mounts and runnable profile entries
   ↓
Gateway readiness and request admission
~~~

### Scalability

Validate the declared mount inventory as a bounded startup artifact and report unresolved mounts.

### Determinism

Manifest and profile editions fix the selected whole-segment owner; reject duplicate conflicting declarations.

### Resource safety

No forwarding for unserved or unverified owner mapping; expose only authorized health metadata.

### Errors

RouteUnsupported, OwnerMappingConflict, OwnerNotReady.

### Serialization

Manifest digest, profile revision, scoped route identity and availability disposition.

### Testing

**Proposed; NotRun.** A manifested route excluded from core profile is unsupported and never forwarded. /books does not accidentally match /book-sync.
