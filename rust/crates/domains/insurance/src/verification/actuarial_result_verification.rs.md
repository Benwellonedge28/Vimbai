<!-- Actuarial Result Verification typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial result verification contract for Insurance `verification`. The pinned owner design declares `src/verification/actuarial_result_verification.rs` at line 1267.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. For actuarial result verification, pin the verification record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
durable legacy and current operation evidence
   ↓
Actuarial Result Verification typed evidence
   ↓
qualification and corrective review
~~~

# Scalability

No semantic limit is imposed on eligible actuarial result verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked. For this typed boundary: Page an original synthetic cut under `source_revision` A; after staging B and one new row, `checkpoint` for A never includes the B-only row. Use a local synthetic fixture; observe no source writes.
