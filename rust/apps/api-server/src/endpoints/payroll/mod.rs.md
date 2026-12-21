# Ownership

This file owns the endpoints / payroll module surface contract for Api Server `endpoints/payroll`. The planned target `src/endpoints/payroll/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 1684.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `attendance.rs`, `benefits.rs`, `compensation.rs`, `contributions.rs`, `deductions.rs`, `earnings.rs`, `employees.rs`, `funding.rs`, `participants.rs`, `payroll_approval.rs`, `payroll_commitment.rs`, `payroll_preparation.rs`, `payroll_review.rs`, `payslips.rs`, `reconciliation.rs`, `routes.rs`, `schemes.rs`, `statements.rs`, `statutory_reports.rs`, `timesheets.rs`, `valuations.rs`. Imports perform no work and confer no authority.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / payroll module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / payroll module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L1684) declares this planned module, not an active implementation. Extend [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) using isolated synthetic fixtures only.

Represent stored payroll batch draft and confirmed paycheck or journal states independently. Existing posted pay history must remain intact after draft success.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
