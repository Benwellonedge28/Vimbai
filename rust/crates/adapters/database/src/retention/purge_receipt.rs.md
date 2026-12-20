<!-- Purge receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/retention/purge_receipt.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Record actual disposition per scope and generation; partial archive blockers remain visible in receipt. No implementation file exists at this planned path at the baseline. The pinned owner design declares `src/retention/purge_receipt.rs` at line 3021.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

A scheduled retention outcome does not become a qualified record-level receipt absent exact owner observation. Record actual disposition per scope and generation; partial archive blockers remain visible in receipt. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Authoritative disposition and hold evidence
   ↓
Purge receipt
   ↓
Qualified policy-bound receipt or blocker
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `LegalHold, IncompleteCoverage or UnapprovedDisclosure` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** Archived integration scenario: Retention  /  NotRun. A purge is staged, then a hold applies before deletion. Refuse purge of exact generation; leave policy decision and protected records intact and avoid claiming completed deletion. Isolated module check: Present synthetic planned deletion for X and owner verification for Y. X remains planned, Y receipt only applies to Y.
