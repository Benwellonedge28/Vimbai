# Ownership

This file owns the error contract for Catalogue `src`. The planned target `src/error.rs` appears in the [pinned master](../CATALOGUE-DESIGN.md) at source line 3486.

Exact owning design pin: [rust/crates/domains/catalogue/CATALOGUE-DESIGN.md:328](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L328).

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Carry error as an explicit typed record of the src boundary, retaining its evidence status and original subject.

**File-specific invariant:** Catalogue error taxonomy preserves unsupported item or unavailable data distinctly from confirmed absence and scope refusal; errors do not disclose protected product or tenant records.

# Integration

```text
authorized scope and qualified product/service identities
   ↓
error
   ↓
versioned catalogue and consumers
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fictional product read has an owner scope mismatch while a second scoped item is truly absent. Return distinct typed statuses with no protected details; NotRun.

Original acceptance trace: `rust/crates/domains/catalogue/CATALOGUE-ACCEPTANCE-160.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
