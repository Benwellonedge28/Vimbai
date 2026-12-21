# Ownership

This file owns the planned `src/concurrency/conflicts/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Distinguish stale revision and known abort from unresolved submit; link conflict to exact original intent and do not auto-merge.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1411; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Distinguish stale revision and known abort from unresolved submit; link conflict to exact original intent and do not auto-merge. Bind authorized scope and the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Conflict view retains observed competing revisions and independent owner outcome evidence without equating missing reply with a rejection. Direct child contracts: `conflict_classification.rs`, `deadlock.rs`, `serialization_conflict.rs`, `uniqueness_conflict.rs`, `write_conflict.rs`.

# Integration

```text
Scoped stable mutation intent and provider outcome
   ↓
Database adapter concurrency/conflicts/mod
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

File-specific proposed acceptance (NotRun): Fixture has two candidate revisions R2/R3 and one observed conflict, no applied result; preserve all references.

Run [DB110-02](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-02) plus positive/negative checks on the module rule: Distinguish stale revision and known abort from unresolved submit; link conflict to exact original intent and do not auto-merge. Verify exact expected scope and effects. New behavior remains NotRun.
