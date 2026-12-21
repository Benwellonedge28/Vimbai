# Ownership

This file owns the decision support / alternatives module surface contract for Costing `decision_support/alternatives`. Planned target `src/decision_support/alternatives/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 2116.

Exact planned placement: [pinned master](../../../COSTING-DESIGN.md) at source line 2116; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Declare only these mapped child interfaces: `constrained_product_mix.rs`, `further_processing.rs`, `insourcing_analysis.rs`, `make_or_buy.rs`, `outsourcing_analysis.rs`, `product_discontinuation.rs`, `replacement_analysis.rs`, `shutdown_or_continue.rs`, `special_order_acceptance.rs`. Registration does not execute work.

Reconciliation rule: Alternative descriptors preserve the observed capacity source separately from hypothetical requested volume and retain the unqualified gap; enumeration does not recommend or execute an alternative. Exact direct child contracts: `constrained_product_mix.rs`, `further_processing.rs`, `insourcing_analysis.rs`, `make_or_buy.rs`, `outsourcing_analysis.rs`, `product_discontinuation.rs`, `replacement_analysis.rs`, `shutdown_or_continue.rs`, `special_order_acceptance.rs`. Direct child contracts: `constrained_product_mix.rs`, `further_processing.rs`, `insourcing_analysis.rs`, `make_or_buy.rs`, `outsourcing_analysis.rs`, `product_discontinuation.rs`, `replacement_analysis.rs`, `shutdown_or_continue.rs`, `special_order_acceptance.rs`.

# Integration

```text
scenario assumptions and capacity evidence
   ↓
decision support / alternatives module surface
   ↓
management decision review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate decision support / alternatives module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A synthetic alternative requests 12 units and supplies independently observed capacity 10; return the recorded 10 and separate unresolved 2-unit gap, not 10 as complete fulfillment or an executed action.

Use [M](../../../COSTING-ACCEPTANCE-149.md#m) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
