# Ownership

This file owns the lib contract for Catalogue `src`. The planned target `src/lib.rs` appears in the [pinned master](../CATALOGUE-DESIGN.md) at source line 3485.

Exact owning design pin: [rust/crates/domains/catalogue/CATALOGUE-DESIGN.md:3485](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3485).

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Carry lib as an explicit typed record of the src boundary, retaining its evidence status and original subject.

**File-specific invariant:** Catalog root exposes descriptive office stationery offering records without inferring Inventory quantities, sale or settlement from active catalogue state. Direct owner-local child contracts: `attributes/mod.rs.md`, `availability/mod.rs.md`, `bulk/mod.rs.md`, `bundles/mod.rs.md`, `catalogues/mod.rs.md`, `categories/mod.rs.md`, `channels/mod.rs.md`, `classification/mod.rs.md`, `commercial_terms/mod.rs.md`, `compatibility/mod.rs.md`, `compatibility_rules/mod.rs.md`, `concurrency/mod.rs.md`, `contracts/mod.rs.md`, `diagnostics/mod.rs.md`, `error.rs.md`, `events/mod.rs.md`, `export/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `governance/mod.rs.md`, `idempotency/mod.rs.md`, `identifiers/mod.rs.md`, `import/mod.rs.md`, `integration/mod.rs.md`, `lifecycle/mod.rs.md`, `localisation/mod.rs.md`, `locations/mod.rs.md`, `markets/mod.rs.md`, `measurement/mod.rs.md`, `media/mod.rs.md`, `migration/mod.rs.md`, `offerings/mod.rs.md`, `offline/mod.rs.md`, `packaging/mod.rs.md`, `persistence/mod.rs.md`, `pricing/mod.rs.md`, `privacy/mod.rs.md`, `products/mod.rs.md`, `publication/mod.rs.md`, `quality/mod.rs.md`, `queries/mod.rs.md`, `recovery/mod.rs.md`, `registry/mod.rs.md`, `relationships/mod.rs.md`, `resources/mod.rs.md`, `result.rs.md`, `search/mod.rs.md`, `services/mod.rs.md`, `sourcing/mod.rs.md`, `specifications/mod.rs.md`, `statistics/mod.rs.md`, `traceability/mod.rs.md`, `variants/mod.rs.md`, `verification/mod.rs.md`, `versioning/mod.rs.md`, `warranties/mod.rs.md`.

# Integration

```text
authorized scope and qualified product/service identities
   ↓
lib
   ↓
versioned catalogue and consumers
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityConflict`, `ScopeMismatch`, `UnknownEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CatalogueId`, `OfferingId`, `Scope`, `Kind`, `OwnerRef`, `ExternalAlias`, `Edition`, `EffectivePeriod`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L](../CATALOGUE-ACCEPTANCE-160.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** One catalogue listing of an active pen definition with no current stock evidence displays descriptive status only and unknown stock.

Original acceptance trace: `rust/crates/domains/catalogue/CATALOGUE-ACCEPTANCE-160.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
