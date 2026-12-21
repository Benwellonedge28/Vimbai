# Ownership

This file owns the categories / agriculture / pulses module surface contract for Commodities `categories/agriculture/pulses`. The planned target `src/categories/agriculture/pulses/mod.rs` appears in the [pinned master](../../../../COMMODITIES-DESIGN.md) at source line 539.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. Expose only the applicable mapped interfaces: `specification.rs`. Importing a module does not adopt a rule or change canonical records.

Expose only the mapped pulse specification under the exact source class and edition without claiming inventory possession.

# Integration

```text
approved merchandise metadata and authoritative classification references
   ↓
categories / agriculture / pulses module surface
   ↓
Catalogue and transaction input qualification
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible categories / agriculture / pulses module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A pulse descriptor with an omitted specification reference yields incomplete view rather than assumed available stock.

Apply [K01](../../../../COMMODITIES-ACCEPTANCE-172.md#k01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
