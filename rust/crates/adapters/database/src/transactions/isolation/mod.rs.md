# Ownership

This file owns the planned `src/transactions/isolation/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Declare and test actual anomalies excluded in each provider mode, refusing unavailable required semantics.

No implementation file exists at this planned path at the baseline.

Exact planned location: [pinned master](../../../DATABASE-DESIGN.md) line 1331; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Declare and test actual anomalies excluded in each provider mode, refusing unavailable required semantics. Bind authorized scope and the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Compose exact provider isolation capability and observed test evidence; labels alone do not qualify requested semantics. Exact direct child contracts: `isolation_level.rs`, `isolation_negotiation.rs`, `isolation_requirement.rs`, `isolation_verification.rs`.

# Integration

```text
Scoped stable mutation intent and provider outcome
   ↓
Database adapter transactions/isolation/mod
   ↓
Stable qualified mutation receipt
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `RevisionConflict, KnownAbort or OutcomeUnknown` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Provider A advertises mode M but test evidence for required isolation absent; result unknown rather than verified M.

Run [DB110-02](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-02) plus positive/negative checks on the module rule: Declare and test actual anomalies excluded in each provider mode, refusing unavailable required semantics. Verify exact expected scope and effects. New behavior remains NotRun.
