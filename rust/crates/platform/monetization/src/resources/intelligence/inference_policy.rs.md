<!-- Resources / inference policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the inference policy contract for Monetization `resources/intelligence`. The planned target `src/resources/intelligence/inference_policy.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1487.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. For inference policy, pin the resources / intelligence record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Descriptive catalogue or compatibility metadata only. No prices, price recommendations, commercial claims, transactions or access decisions are authorized or produced here.

# Integration

~~~text
authorized subscription scope and verified usage observations
   ↓
Resources / inference policy
   ↓
commercial capacity evaluation
~~~

# Scalability

No semantic limit is imposed on eligible inference policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resources/intelligence/inference_policy.rs, use an isolated fixture for this contract: For inference policy, pin the resources / intelligence record, effective window and scope. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
