<!-- Resource Isolation Binding scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource isolation binding contract for Alerts `isolation`. The pinned owner design declares `src/isolation/resource_isolation_binding.rs` at line 1637.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For resource isolation binding, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Resource Isolation Binding scoped contract
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible resource isolation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have equal alert counts but one migration target points to another tenant. Block cutover and keep simulated metrics separate from observed events. File-specific observation to verify: For resource isolation binding, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
