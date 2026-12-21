<!-- Retention Policy Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the retention policy binding contract for Receivables `privacy`. The pinned owner design declares `src/privacy/retention_policy_binding.rs` at line 2413.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Carry retention policy binding with the exact named privacy record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
authorized policy and qualified source evidence
   ↓
Retention Policy Binding
   ↓
least-privilege controls and independent review
~~~

# Scalability

No semantic limit is imposed on eligible retention policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A reviewer loses authorization after a recovery document is queued for view. Prevent both body and existence disclosure; old approval is not reused. For the retention policy binding boundary, assert the named invariant without changing owner state; record missing coverage separately.
