# Ownership

This file owns the planned `src/idempotency/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Compare scoped original effect and canonical content, return original result on proven replay and keep unknowns unresolved pending lookup.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 1449; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Compare scoped original effect and canonical content, return original result on proven replay and keep unknowns unresolved pending lookup. Bind authorized scope and the applicable `ScopeKey, EffectId, ExpectedRevision, EvidenceCut, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: A repeated original operation ID with different payload is a conflict, not another operation. Direct child contracts: `commitment_receipt.rs`, `conflicting_operation.rs`, `duplicate_detection.rs`, `idempotency_verification.rs`, `operation_claim.rs`, `operation_key.rs`, `operation_registry.rs`, `operation_scope.rs`, `operation_state.rs`, `replay.rs`, `request_fingerprint_binding.rs`, `retention_binding.rs`, `uncertain_operation.rs`.

# Integration

```text
Scoped stable mutation intent and provider outcome
   ↓
Database adapter idempotency/mod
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

File-specific proposed acceptance (NotRun): Repeat synthetic ID O1 with payload P1 then P2; expect original result retained and conflict.

Run [DB110-02](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-02) plus positive/negative checks on the module rule: Compare scoped original effect and canonical content, return original result on proven replay and keep unknowns unresolved pending lookup. Verify exact expected scope and effects. New behavior remains NotRun.
