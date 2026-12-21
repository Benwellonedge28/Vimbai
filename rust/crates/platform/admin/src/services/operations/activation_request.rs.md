# Ownership

This file owns the activation request contract for Admin `services/operations`. The planned target `src/services/operations/activation_request.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1539.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 1539; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Catalogue samples and timestamped display rows do not establish live readiness. Quotas are operational, not limits on legitimate accounting data or ownership. For activation request, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

Reconciliation rule: Service activation request history records named service, requested configuration edition and request reference separately from owner-reported activation.

# Integration

```text
scoped operational readings and configured allocation policy
   ↓
activation request
   ↓
operator projection and maintenance review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible activation request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HealthUnknown`, `PolicyMissing`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_ref`, `health_basis`, `evidence_time`, `budget_edition`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture service S activation requested at edition 4 while last owner observation remains inactive; report retains request and inactive observation.

Apply [A04](../../../ADMIN-ACCEPTANCE-174.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
