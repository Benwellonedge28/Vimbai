<!-- Src Locations Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `capacity_validation.rs`, `compatibility_validation.rs`, `hierarchy_validation.rs`, `location_eligibility.rs`. The pinned owner design declares `src/locations/validation/mod.rs` at line 585.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Expose these mapped children: `capacity_validation.rs`, `compatibility_validation.rs`, `hierarchy_validation.rs`, `location_eligibility.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `capacity_validation.rs`, `compatibility_validation.rs`, `hierarchy_validation.rs`, `location_eligibility.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified Catalogue identity and scoped warehouse evidence
   ↓
Src Locations Validation module boundary
   ↓
Inventory item and location registry
~~~

# Scalability

No semantic limit is imposed on eligible locations / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same barcode under two authorized catalogue editions and scopes must not merge two stock records. A warehouse rename preserves original location identity and past movements. In a synthetic composition fixture, import each previously qualified child (`capacity_validation.rs`, `compatibility_validation.rs`, `hierarchy_validation.rs`, `location_eligibility.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
