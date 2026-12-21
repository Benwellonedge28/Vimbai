<!-- Incomplete Subprocess typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the incomplete subprocess contract for Workflow `recovery/reconciliation`. The pinned owner design declares `src/recovery/reconciliation/incomplete_subprocess.rs` at line 2287.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Carry incomplete subprocess as an explicit recovery / reconciliation record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Integration

~~~text
original scoped operation and externally owned decision evidence
   ↓
Incomplete Subprocess typed evidence
   ↓
durable recovery and controlled reversals
~~~

# Scalability

No semantic limit is imposed on eligible incomplete subprocess work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Owner commits once then reply lost; query original receipt before retry. Cancellation records what remains applied, and no automatic reversal or financial write occurs. For this typed boundary: Provide independently qualified `OwnerReceipt` for prior `ExpectedRevision` A and an unavailable source for B. The reported `Outcome` for B remains unqualified; A and its evidence remain unchanged. Use a local synthetic fixture; observe no source writes.
