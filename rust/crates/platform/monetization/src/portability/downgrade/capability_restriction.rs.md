<!-- Capability Restriction typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability restriction contract for Monetization `portability/downgrade`. The pinned owner design declares `src/portability/downgrade/capability_restriction.rs` at line 1705.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. For capability restriction, use current scoped authority and explicit policy edition; cached or commercial status cannot broaden rights. Redact private details in failure and diagnostics.

# Integration

~~~text
durable original merchant intent and scoped entitlement state
   ↓
Capability Restriction typed evidence
   ↓
recovery and portability owners
~~~

# Scalability

No semantic limit is imposed on eligible capability restriction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose the response after a verified subscription commit. Retrieve the original result on retry; do not request a second charge or create a second active subscription. For this typed boundary: Page an original synthetic cut under `writer_epoch` A; after staging B and one new row, `checkpoint` for A never includes the B-only row. Use a local synthetic fixture; observe no source writes.
