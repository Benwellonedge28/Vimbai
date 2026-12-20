<!-- Costing healthcare facility costing contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the healthcare facility costing contract for Costing `industry/healthcare`. Planned target `src/industry/healthcare/healthcare_facility_costing.rs` appears in the pinned master at source line 2429.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

A sector profile declares its source references, approved owner and cost basis without granting authority over the sector or hiding missing data. Apply privacy policy to references that can expose person-level data. Carry healthcare facility costing as a typed input or output of the declared industry / healthcare contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
industry profile and qualified source inputs
   ↓
Costing healthcare facility costing contract
   ↓
sector-specific cost object consumers
~~~

# Scalability

No semantic limit is imposed on legitimate healthcare facility costing inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnsupportedProfile`, `ScopeMismatch`, `ReferenceMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProfileId`, `ProfileRevision`, `Scope`, `CostObjectId`, `Unit`, `Currency`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Run the same qualified USD 20 source in two eligible profile fixtures with different report presentation. The presentation differs but source ID, exact input and ownership remain unchanged. Separate synthetic fixture: Compare an explicit exact zero healthcare facility costing from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
