<!-- Costing rehabilitation cost reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the rehabilitation cost reference contract for Costing `industry/extractive`. Planned target `src/industry/extractive/rehabilitation_cost_reference.rs` appears in the pinned master at source line 2442.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

A sector profile declares its source references, approved owner and cost basis without granting authority over the sector or hiding missing data. Apply privacy policy to references that can expose person-level data. Rehabilitation cost reference binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

# Integration

~~~text
industry profile and qualified source inputs
   ↓
Costing rehabilitation cost reference contract
   ↓
sector-specific cost object consumers
~~~

# Scalability

No semantic limit is imposed on legitimate rehabilitation cost reference inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnsupportedProfile`, `ScopeMismatch`, `ReferenceMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProfileId`, `ProfileRevision`, `Scope`, `CostObjectId`, `Unit`, `Currency`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Run the same qualified USD 20 source in two eligible profile fixtures with different report presentation. The presentation differs but source ID, exact input and ownership remain unchanged. Separate synthetic fixture: Reuse the display label of rehabilitation cost reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
