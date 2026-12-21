# Ownership

This file owns the planned `src/compatibility/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Expose a compatibility layer, not another business or ledger engine. Remove legacy routes only after independently verified parity.

No implementation file exists at this planned path at the baseline. [lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/lib.rs) gives BookScope a subject, Book and optional seek ID and defaults Graph atomic posting receipts to unsupported. An optional legacy seek value is not by itself a validated snapshot cursor.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 3194; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Expose a compatibility layer, not another business or ledger engine. Remove legacy routes only after independently verified parity. Bind authorized scope and the applicable `StoreId, ProviderEpoch, ScopeKey, CapabilityRef, OperationId` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Compatibility facade retains requested interface version and observed provider version independently of qualification. Direct child contracts: `amounts_facade.rs`, `book_scope_facade.rs`, `compatibility_verification.rs`, `deprecation_registry.rs`, `graph_facade.rs`, `legacy_posting_mapping.rs`, `legacy_query_mapping.rs`, `legacy_record_kind_mapping.rs`, `legacy_schema_mapping.rs`, `read_facade.rs`, `records_facade.rs`, `shared_records_facade.rs`, `write_facade.rs`.

# Integration

```text
Admitted provider and authorized application request
   ↓
Database adapter compatibility/mod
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

File-specific proposed acceptance (NotRun): Fixture requests version V2 and adapter declares V1; report mismatch and no qualified upgrade.

Run [DB110-01](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-01) plus positive/negative checks on the module rule: Expose a compatibility layer, not another business or ledger engine. Remove legacy routes only after independently verified parity. Verify exact expected scope and effects. New behavior remains NotRun.
