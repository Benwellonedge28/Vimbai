<!-- Mapping scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the mapping contract for Commodities `standards/hs`. The pinned owner design declares `src/standards/hs/mapping.rs` at line 908.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. For mapping, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
approved merchandise metadata and authoritative classification references
   ↓
Mapping scoped evidence
   ↓
Catalogue and transaction input qualification
~~~

# Scalability

No semantic limit is imposed on eligible mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A synthetic register assigns two dated classification references to the same commodity. A current-date lookup preserves correct source edition; an overlapping conflicting assignment is unresolved rather than presumed applicable.
