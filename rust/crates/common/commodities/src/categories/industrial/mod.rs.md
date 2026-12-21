# Ownership

This file owns the categories / industrial module surface contract for Commodities `categories/industrial`. The planned target `src/categories/industrial/mod.rs` appears in the [pinned master](../../../COMMODITIES-DESIGN.md) at source line 633.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. Expose only the applicable mapped interfaces: `material_specification.rs`. Importing a module does not adopt a rule or change canonical records.

Expose the mapped industrial material specification as an already supplied record reference, not a technical process definition.

# Integration

```text
approved merchandise metadata and authoritative classification references
   ↓
categories / industrial module surface
   ↓
Catalogue and transaction input qualification
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible categories / industrial module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic industrial class label has no approved specification link; its qualified specification view remains unavailable.

Apply [K01](../../../COMMODITIES-ACCEPTANCE-172.md#k01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
