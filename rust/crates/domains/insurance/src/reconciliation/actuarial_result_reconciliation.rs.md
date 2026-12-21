<!-- Actuarial Result Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial result reconciliation contract for Insurance `reconciliation`. The pinned owner design declares `src/reconciliation/actuarial_result_reconciliation.rs` at line 1183.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For actuarial result reconciliation, pin the reconciliation record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
durable legacy and current operation evidence
   ↓
Actuarial Result Reconciliation
   ↓
qualification and corrective review
~~~

# Scalability

No semantic limit is imposed on eligible actuarial result reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked. For the actuarial result reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
