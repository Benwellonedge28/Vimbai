<!-- Src Sourcing Comparison module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named comparison module interfaces, including `comparable_offering.rs`, `comparison_context.rs`, `comparison_result.rs`, `measurement_alignment.rs`. The pinned owner design declares `src/sourcing/comparison/mod.rs` at line 1184.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A catalogue listing, vendor assertion or stale cached quantity cannot prove inventory ownership, availability or safety. Record known physical facts and evidence status from their owner; order capability does not reserve stock. Expose these mapped children: `comparable_offering.rs`, `comparison_context.rs`, `comparison_result.rs`, `measurement_alignment.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `comparable_offering.rs`, `comparison_context.rs`, `comparison_result.rs`, `measurement_alignment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified Inventory availability, supplier and Quality evidence
   ↓
Src Sourcing Comparison module boundary
   ↓
advertised availability and provenance views
~~~

# Scalability

No semantic limit is imposed on eligible sourcing / comparison module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnverified`, `SourceIncomplete`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProductId`, `OfferingEdition`, `InventorySnapshot`, `Scope`, `SourceRef`, `Basis`, `AvailabilityStatus`, `QualityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Catalogue shows an active listing with cached quantity 10 but no fresh qualified Inventory snapshot. Display Unknown/marked stale, never guarantee 10 sellable. In a synthetic composition fixture, import each previously qualified child (`comparable_offering.rs`, `comparison_context.rs`, `comparison_result.rs`, `measurement_alignment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
