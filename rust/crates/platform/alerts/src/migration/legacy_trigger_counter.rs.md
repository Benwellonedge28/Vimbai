<!-- Legacy Trigger Counter evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy trigger counter contract for Alerts `migration`. The pinned owner design declares `src/migration/legacy_trigger_counter.rs` at line 2460.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For legacy trigger counter, record the migration fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Legacy Trigger Counter evidence boundary
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible legacy trigger counter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have equal alert counts but one migration target points to another tenant. Block cutover and keep simulated metrics separate from observed events. Proposed file-specific synthetic fixture: Compare verified counter zero and unavailable historic counter data; preserve separate statuses.
