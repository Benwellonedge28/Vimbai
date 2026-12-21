<!-- Retention verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/retention/retention_verification.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Reopen affected store/archives and compare scoped outcomes through qualified access, rather than counting delete commands. No implementation file exists at this planned path at the baseline. The pinned owner design declares `src/retention/retention_verification.rs` at line 3022.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Independently verify post-operation coverage against the exact previously qualified scope, not only before/after row totals. Reopen affected store/archives and compare scoped outcomes through qualified access, rather than counting delete commands. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Authoritative disposition and hold evidence
   ↓
Retention verification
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

**Proposed; NotRun.** Archived integration scenario: Retention  /  NotRun. A purge is staged, then a hold applies before deletion. Refuse purge of exact generation; leave policy decision and protected records intact and avoid claiming completed deletion. Isolated module check: Retain three toy rows but swap one scoped identity relative to expected view. Verification shows mismatch despite equal record count.
