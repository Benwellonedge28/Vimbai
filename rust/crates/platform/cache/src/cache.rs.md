# cache.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The hit rate is hundredths with two places as text, and null while nothing was read. The tests of this file hold both.

**Contract:** TRUST8-129 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/src/cache.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Key authorized projections by exact scope and source/policy revision; cache never authorizes.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CacheScopeOrRevisionMismatch gives no qualified hit. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-129-A1

Change policy revision while key display same and no prior projection leaks. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Coherence fence for delayed refills

### Ownership

Cache owns expiry, read-through and invalidation for a derived scoped projection.

### Does not own

It does not own authoritative records, cross-Book authorization, or the current validity of a source receipt.

### Invariants

Preserve legacy TTL and existing response shape. A qualified refill captures Book, projection and generation at start. At publish compare-and-set using the same current generation, source revision and authorization. Invalidation advances generation before acknowledging it. A response started in generation 7 cannot populate generation 8 even if its TTL remains. Fall back to the current authorized owner read, or return unavailable; never convert a miss or stale result into zero or absence.

### Integration

~~~text
Authorized source revision + generation barrier
   ↓
Cache compare-and-set refill
   ↓
Authorized consumers or ordinary owner fallback
~~~

### Scalability

Use scoped capacity and bounded coalescing only for identical generation, projection and authorization keys.

### Determinism

Pin effective time, source revision, authority decision and generation. Reject stale refs deterministically at publish and read.

### Resource safety

Use safe Rust, no payload retention across scopes, bounded refill work and no stale private metadata output.

### Errors

GenerationMismatch refuses publication; ResourceUnavailable cannot be reported as a confirmed empty source.

### Serialization

Carry namespace, Book, projection, source generation, observed source revision, authority revision and expiry outcome.

### Testing

**Proposed; NotRun.** Hold a generation-7 refill, invalidate to 8, then deliver the old response. Reject its publication while allowing a separately authorized generation-8 refill. No stale title or balance is returned.
