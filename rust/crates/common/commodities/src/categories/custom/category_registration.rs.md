<!-- Commodities category registration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the category registration contract for Commodities `categories/custom`. The planned target `src/categories/custom/category_registration.rs` appears in the pinned master at source line 672.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. For category registration, carry declared exact value, typed units, effective basis and source reference. A missing rate, unsupported precision or display rounding cannot become a canonical amount.

# Integration

~~~text
approved merchandise metadata and authoritative classification references
   ↓
Commodities category registration contract
   ↓
Catalogue and transaction input qualification
~~~

# Scalability

No semantic limit is imposed on eligible category registration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two commodity grades have the same market nickname: keep separate identities and require an explicit mapping before accepting a product reference. Verify the category registration result tracks its own scoped evidence; an unavailable owner result stays unresolved.
