<!-- Src Cost Centres composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `administrative_centre.rs`, `controllability_profile.rs`, `cost_centre.rs`, `cost_centre_assignment.rs`, `cost_centre_hierarchy.rs`, `cost_centre_history.rs`, `cost_centre_registry.rs`, `cost_centre_relationship.rs`, `cost_centre_transfer.rs`, `cost_responsibility.rs`, `investment_centre_reference.rs`, `production_centre.rs`, `profit_centre_reference.rs`, `responsibility_assignment.rs`, `responsibility_centre.rs`, `responsibility_history.rs`, `revenue_centre_reference.rs`, `service_centre.rs`, `support_centre.rs`, `virtual_cost_centre.rs`. The pinned owner design declares `src/cost_centres/mod.rs` at line 631.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Declare only these mapped child interfaces: `administrative_centre.rs`, `controllability_profile.rs`, `cost_centre.rs`, `cost_centre_assignment.rs`, `cost_centre_hierarchy.rs`, `cost_centre_history.rs`, `cost_centre_registry.rs`, `cost_centre_relationship.rs`, `cost_centre_transfer.rs`, `cost_responsibility.rs`, `investment_centre_reference.rs`, `production_centre.rs`, `profit_centre_reference.rs`, `responsibility_assignment.rs`, `responsibility_centre.rs`, `responsibility_history.rs`, `revenue_centre_reference.rs`, `service_centre.rs`, `support_centre.rs`, `virtual_cost_centre.rs`. Registration does not execute work. Preserve child authority for `administrative_centre.rs`, `controllability_profile.rs`, `cost_centre.rs`, `cost_centre_assignment.rs`, `cost_centre_hierarchy.rs`, `cost_centre_history.rs`, `cost_centre_registry.rs`, `cost_centre_relationship.rs`, `cost_centre_transfer.rs`, `cost_responsibility.rs`, `investment_centre_reference.rs`, `production_centre.rs`, `profit_centre_reference.rs`, `responsibility_assignment.rs`, `responsibility_centre.rs`, `responsibility_history.rs`, `revenue_centre_reference.rs`, `service_centre.rs`, `support_centre.rs`, `virtual_cost_centre.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
scope and object registry
   ↓
Src Cost Centres composition contract
   ↓
costing command and read services
~~~

# Scalability

No semantic limit is imposed on legitimate cost centres module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it. Independently exercise the boundary with `administrative_centre.rs`, `controllability_profile.rs`, `cost_centre.rs`, `cost_centre_assignment.rs`, `cost_centre_hierarchy.rs`, `cost_centre_history.rs`, `cost_centre_registry.rs`, `cost_centre_relationship.rs`, `cost_centre_transfer.rs`, `cost_responsibility.rs`, `investment_centre_reference.rs`, `production_centre.rs`, `profit_centre_reference.rs`, `responsibility_assignment.rs`, `responsibility_centre.rs`, `responsibility_history.rs`, `revenue_centre_reference.rs`, `service_centre.rs`, `support_centre.rs`, `virtual_cost_centre.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
