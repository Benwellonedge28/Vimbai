# Ownership

This file owns the planned `src/privacy_binding/privacy_verification.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Verify output contains required fields and no excluded data, including archive and error variants, not just the visible main result.

No implementation file exists at this planned path at the baseline.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:2189](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L2189).

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Verify output contains required fields and no excluded data, including archive and error variants, not just the visible main result. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

**File-specific invariant:** Privacy verification-readiness report associates external review/verification reference, exact edition and outcome category, not an inferred compliance result.

# Integration

```text
Authoritative disposition and hold evidence
   ↓
Database adapter privacy_binding/privacy_verification
   ↓
Qualified policy-bound receipt or blocker
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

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

Run [DB110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10) plus positive/negative checks on the module rule: Verify output contains required fields and no excluded data, including archive and error variants, not just the visible main result. Verify exact expected scope and effects. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** Two synthetic summaries use the same verification label but one lacks an evidence edition. Return distinct qualified-reference/unknown statuses, and no actual content or legal determination.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10`. This is design qualification only; execution and owner acceptance remain NotRun.
