<!-- Costing product discontinuation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the product discontinuation contract for Costing `decision_support/alternatives`. Planned target `src/decision_support/alternatives/product_discontinuation.rs` appears in the pinned master at source line 2119.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Carry product discontinuation as a typed input or output of the declared decision support / alternatives contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
scenario assumptions and capacity evidence
   ↓
Costing product discontinuation contract
   ↓
management decision review
~~~

# Scalability

No semantic limit is imposed on legitimate product discontinuation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for product discontinuation from another Book or owner revision. The current product discontinuation evidence must not qualify, even with equal values; neither record is rewritten.
