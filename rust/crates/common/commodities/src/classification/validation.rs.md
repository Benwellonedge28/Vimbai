<!-- Validation scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Commodities `classification`. The pinned owner design declares `src/classification/validation.rs` at line 520.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. For validation, keep independent source evidence, lineage and verification status. Valid syntax, supplier claims and partial matches never mark acceptance by themselves.

# Integration

~~~text
approved merchandise metadata and authoritative classification references
   ↓
Validation scoped contract
   ↓
Catalogue and transaction input qualification
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two commodity grades have the same market nickname: keep separate identities and require an explicit mapping before accepting a product reference. File-specific observation to verify: For validation, keep independent source evidence, lineage and verification status. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
