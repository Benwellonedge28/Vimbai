# Ownership

This file owns the planned `src/contracts/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Export scope-safe capability contracts without embedding business authorization or one preferred provider semantics.

No implementation file exists at this planned path at the baseline. [lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/lib.rs) gives BookScope a subject, Book and optional seek ID and defaults Graph atomic posting receipts to unsupported. An optional legacy seek value is not by itself a validated snapshot cursor.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 436; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Export scope-safe capability contracts without embedding business authorization or one preferred provider semantics. Bind authorized scope and the applicable `StoreId, ProviderEpoch, ScopeKey, CapabilityRef, OperationId` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Provider-neutral contracts preserve explicit result semantics independent of provider name. Direct child contracts: `backup_store.rs`, `capability_contract.rs`, `conformance_contract.rs`, `graph.rs`, `migration_store.rs`, `query_store.rs`, `record_store.rs`, `relationship_store.rs`, `snapshot_store.rs`, `streaming_store.rs`, `transaction_store.rs`.

# Integration

```text
Admitted provider and authorized application request
   ↓
Database adapter contracts/mod
   ↓
Qualified storage result or compatibility refusal
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `CapabilityUnavailable, IncompatibleContract or ScopeMismatch` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `StoreId, ProviderEpoch, ScopeKey, CapabilityRef, OperationId` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Two adapters return identical test result records with differing names; expect identical semantic result classification.

Run [DB110-01](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-01) plus positive/negative checks on the module rule: Export scope-safe capability contracts without embedding business authorization or one preferred provider semantics. Verify exact expected scope and effects. New behavior remains NotRun.
