# Ownership

This file owns the routing policy contract for Gateway `configuration/policies`. The planned target `src/configuration/policies/routing_policy.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 552.

Exact planned placement: [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 552; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. For routing policy, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

Reconciliation rule: Routing policy catalogue records policy revision and scope reference as declared configuration, not evidence of active deployment or service health.

# Integration

```text
registered service evidence and scoped policy budget
   ↓
routing policy
   ↓
operators and defensive verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible routing policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic policy P2 is declared while deployed revision remains unknown; display shows P2 and deployment unconfirmed.

Apply [G06](../../../GATEWAY-ACCEPTANCE-174.md#g06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
