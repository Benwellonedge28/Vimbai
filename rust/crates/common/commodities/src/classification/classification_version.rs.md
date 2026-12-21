<!-- Commodities classification version contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification version contract for Commodities `classification`. The planned target `src/classification/classification_version.rs` appears in the pinned master at source line 519.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. For classification version, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

# Integration

~~~text
approved merchandise metadata and authoritative classification references
   ↓
Commodities classification version contract
   ↓
Catalogue and transaction input qualification
~~~

# Scalability

No semantic limit is imposed on eligible classification version work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two commodity grades have the same market nickname: keep separate identities and require an explicit mapping before accepting a product reference. Verify the classification version result tracks its own scoped evidence; an unavailable owner result stays unresolved.
