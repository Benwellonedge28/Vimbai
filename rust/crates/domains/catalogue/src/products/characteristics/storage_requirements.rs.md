# Ownership

This file owns the storage requirements contract for Catalogue `products/characteristics`. The planned target `src/products/characteristics/storage_requirements.rs` appears in the [pinned master](../../../CATALOGUE-DESIGN.md) at pinned source line 447.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Carry storage requirements as an explicit typed record of the products / characteristics boundary, retaining its evidence status and original subject.

Storage metadata preserves units and distinguishes missing guidance from explicitly unrestricted storage.

# Integration

```text
authorized scope and qualified product/service identities
   ↓
storage requirements
   ↓
versioned catalogue and consumers
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible storage requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityConflict`, `ScopeMismatch`, `UnknownEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CatalogueId`, `OfferingId`, `Scope`, `Kind`, `OwnerRef`, `ExternalAlias`, `Edition`, `EffectivePeriod`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Query one paper item with missing guidance and one explicitly unrestricted. Results are distinct and neither creates a compliance finding.

Original acceptance context: Apply [L](../../../CATALOGUE-ACCEPTANCE-160.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
