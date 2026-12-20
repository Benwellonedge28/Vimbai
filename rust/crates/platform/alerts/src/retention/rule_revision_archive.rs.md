<!-- Retention / rule revision archive; planned design only, no implementation claimed. -->

# Ownership

This file owns the rule revision archive contract for Alerts `retention`. The planned target `src/retention/rule_revision_archive.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2146.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For rule revision archive, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Retention / rule revision archive
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible rule revision archive work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/retention/rule_revision_archive.rs, use an isolated fixture for this contract: For rule revision archive, pin rule edition, evidence window, scope and exact occurrence; unknown, suppressed and resolved are distinct dispositions. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
