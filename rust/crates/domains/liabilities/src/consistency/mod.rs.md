<!-- Src Consistency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conflict_detection.rs`, `idempotency_context.rs`, `invariant_validation.rs`, `operation_identity.rs`, `version_preconditions.rs`. The pinned owner design declares `src/consistency/mod.rs` at line 839.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`conflict_detection`, `idempotency_context`, `invariant_validation`, `operation_identity`, `version_preconditions`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `conflict_detection.rs`, `idempotency_context.rs`, `invariant_validation.rs`, `operation_identity.rs`, `version_preconditions.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Scoped write and owner outcomes
   ↓
Src Consistency interface composition
   ↓
Liability consistency gates
~~~

# Scalability

No semantic limit is imposed on valid consistency records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites then recorded edition and scoped event ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Page under a pinned snapshot with bounded buffers and check authorization on resumption; staged offline writes never imply commit.

# Errors

Use typed outcomes for DependencyMissing / AuthorityExpired / OwnerUnavailable / IncompleteCoverage. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `expected_revision`, `scope`, `canonical_intent`, `disposition`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Offline and cutoff (NotRun). Capture a candidate settlement offline with cached policy and rate revision 4; owner withdraws authority before reconnect at revision 5. Do not mutate authoritative liability or mark payment verified; retain provisional state and rejection evidence. A second operation with a known prior commit but delayed notification resolves original ID without new effect. Preserve report view when a later correction is backdated. For this module, compare closure over `conflict_detection.rs`, `idempotency_context.rs`, `invariant_validation.rs`, `operation_identity.rs`, `version_preconditions.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
