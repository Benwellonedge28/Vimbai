<!-- Services / restriction request; planned design only, no implementation claimed. -->

# Ownership

This file owns the restriction request contract for Admin `services/operations`. The planned target `src/services/operations/restriction_request.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1540.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Catalogue samples and timestamped display rows do not establish live readiness. Quotas are operational, not limits on legitimate accounting data or ownership. For restriction request, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
scoped operational readings and configured allocation policy
   ↓
Services / restriction request
   ↓
operator projection and maintenance review
~~~

# Scalability

No semantic limit is imposed on eligible restriction request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HealthUnknown`, `PolicyMissing`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_ref`, `health_basis`, `evidence_time`, `budget_edition`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/services/operations/restriction_request.rs, use an isolated fixture for this contract: For restriction request, pin exact intended scope, payload and effective edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
