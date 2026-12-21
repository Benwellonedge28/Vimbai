<!-- Readiness; planned design only, no implementation claimed. -->

# Ownership

This file owns the readiness contract for Capabilities `execution`. The planned target `src/execution/readiness.rs` is declared in its pinned owner design, line 1602.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For readiness, pin the execution record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Readiness
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible readiness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A registered internal task accepts a request then loses its reply; resolve original operation using owner evidence, not success by transport or repeat effect. In the readiness projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
