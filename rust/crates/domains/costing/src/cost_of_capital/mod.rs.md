<!-- Src Cost Of Capital interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_charge_assignment.rs`, `capital_cost_evidence.rs`, `capital_cost_reference.rs`, `cost_of_debt_reference.rs`, `cost_of_equity_reference.rs`, `financing_cost_reference.rs`, `weighted_average_capital_cost_reference.rs`. The pinned owner design declares `src/cost_of_capital/mod.rs` at line 1826.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Declare only these mapped child interfaces: `capital_charge_assignment.rs`, `capital_cost_evidence.rs`, `capital_cost_reference.rs`, `cost_of_debt_reference.rs`, `cost_of_equity_reference.rs`, `financing_cost_reference.rs`, `weighted_average_capital_cost_reference.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `capital_charge_assignment.rs`, `capital_cost_evidence.rs`, `capital_cost_reference.rs`, `cost_of_debt_reference.rs`, `cost_of_equity_reference.rs`, `financing_cost_reference.rs`, `weighted_average_capital_cost_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scenario assumptions and capacity evidence
   ↓
Src Cost Of Capital interface composition
   ↓
management decision review
~~~

# Scalability

No semantic limit is imposed on legitimate cost of capital module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating. For this module, compare closure over `capital_charge_assignment.rs`, `capital_cost_evidence.rs`, `capital_cost_reference.rs`, `cost_of_debt_reference.rs`, `cost_of_equity_reference.rs`, `financing_cost_reference.rs`, `weighted_average_capital_cost_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
