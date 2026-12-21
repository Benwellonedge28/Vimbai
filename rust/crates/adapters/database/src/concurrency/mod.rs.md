# Ownership

This file owns the planned `src/concurrency/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Expose supported optimistic/pessimistic coordination as declared and tested capabilities; never silently downgrade isolation.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 1384; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Expose supported optimistic/pessimistic coordination as declared and tested capabilities; never silently downgrade isolation. Bind authorized scope and the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Concurrency facade retains explicit expected and observed version records, resource observation grades and backend-specific conformance. Direct child contracts: `concurrency_context.rs`, `concurrency_requirement.rs`, `conflicts/mod.rs`, `coordination/mod.rs`, `optimistic/mod.rs`, `pessimistic/mod.rs`, `verification/mod.rs`.

# Integration

```text
Scoped stable mutation intent and provider outcome
   ↓
Database adapter concurrency/mod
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

File-specific proposed acceptance (NotRun): Fixture one backend tested, another unavailable; preserve scope and no universal conformance claim.

Run [DB110-02](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-02) plus positive/negative checks on the module rule: Expose supported optimistic/pessimistic coordination as declared and tested capabilities; never silently downgrade isolation. Verify exact expected scope and effects. New behavior remains NotRun.
