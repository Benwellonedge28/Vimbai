<!-- Licence Metric evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the licence metric contract for Catalogue `offerings/digital`. The pinned owner design declares `src/offerings/digital/licence_metric.rs` at line 559.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Carry licence metric as an explicit typed record of the offerings / digital boundary, retaining its evidence status and original subject.

# Integration

~~~text
authorized scope and qualified product/service identities
   ↓
Licence Metric evidence boundary
   ↓
versioned catalogue and consumers
~~~

# Scalability

No semantic limit is imposed on eligible licence metric work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityConflict`, `ScopeMismatch`, `UnknownEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CatalogueId`, `OfferingId`, `Scope`, `Kind`, `OwnerRef`, `ExternalAlias`, `Edition`, `EffectivePeriod`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Renaming an offering retains the original ID and quote links. The same alias used by another authorized Catalogue cannot bind that entry by label. At the licence metric boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry licence metric as an explicit typed record of the offerings / digital boundary, retaining its evidence status and original subject. Compare the independent source result, not an inferred write.
