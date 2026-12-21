# Ownership

This file owns the planned `src/integration/tenancy/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Bind accepted tenancy context and enforce boundary per provider path without managing organization lifecycle.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2641; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Bind accepted tenancy context and enforce boundary per provider path without managing organization lifecycle. Bind authorized scope and the applicable `ComponentId, ScopeKey, OperationId, PolicyEpoch, EffectReceiptRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Persistence record scope preserves the supplied opaque owner identifier and never derives it from labels. Direct child contracts: `book_scope_binding.rs`, `organisation_scope_binding.rs`.

# Integration

```text
Owning platform component and verified storage context
   ↓
Database adapter integration/tenancy/mod
   ↓
Qualified scoped component result
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `UnavailableBoundary, ScopeMismatch or StaleAuthority` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ComponentId, ScopeKey, OperationId, PolicyEpoch, EffectReceiptRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Two owners share display name; expect two distinct scoped record references.

Run [DB110-07](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-07) plus positive/negative checks on the module rule: Bind accepted tenancy context and enforce boundary per provider path without managing organization lifecycle. Verify exact expected scope and effects. New behavior remains NotRun.
