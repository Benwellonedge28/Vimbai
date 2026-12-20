<!-- Costing depreciation element contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the depreciation element contract for Costing `cost_elements/categories`. Planned target `src/cost_elements/categories/depreciation_element.rs` appears in the pinned master at source line 548.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Carry depreciation element as a typed input or output of the declared cost elements / categories contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
scope and object registry
   ↓
Costing depreciation element contract
   ↓
costing command and read services
~~~

# Scalability

No semantic limit is imposed on legitimate depreciation element inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for depreciation element from another Book or owner revision. The current depreciation element evidence must not qualify, even with equal values; neither record is rewritten.
