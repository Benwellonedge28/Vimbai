# Ownership

This file owns the decision support module surface contract for Costing `decision_support`. Planned target `src/decision_support/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 2108.

Exact planned placement: [pinned master](../../COSTING-DESIGN.md) at source line 2108; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Declare only these mapped child interfaces: `alternatives/`, `costing_decision.rs`, `decision_alternative.rs`, `decision_assumption.rs`, `decision_constraint.rs`, `decision_context.rs`, `evaluation/`. Registration does not execute work.

Reconciliation rule: Decision support facade distinguishes measured constraints, hypothetical assumptions, and evaluated proposal records; none are owner acceptance or action evidence. Exact direct child contracts: `alternatives/mod.rs`, `costing_decision.rs`, `decision_alternative.rs`, `decision_assumption.rs`, `decision_constraint.rs`, `decision_context.rs`, `evaluation/mod.rs`. Direct child contracts: `alternatives/mod.rs`, `costing_decision.rs`, `decision_alternative.rs`, `decision_assumption.rs`, `decision_constraint.rs`, `decision_context.rs`, `evaluation/mod.rs`.

# Integration

```text
scenario assumptions and capacity evidence
   ↓
decision support module surface
   ↓
management decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate decision support module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Supply two abstract proposal records equal in requested units but referencing capacity observation editions C1 and C2; retain separate scoped proposal outcomes, flag unverified assumption for the missing evidence, and create no decision execution or journal.

Use [M](../../COSTING-ACCEPTANCE-149.md#m) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
