<!-- Receivables credit exception policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the credit exception policy contract for Receivables `policies/credit`. The planned target `src/policies/credit/credit_exception_policy.rs` appears in the pinned master at source line 2720.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Carry credit exception policy with the exact named policies / credit record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
authorized policy and qualified source evidence
   ↓
Receivables credit exception policy contract
   ↓
least-privilege controls and independent review
~~~

# Scalability

No semantic limit is imposed on eligible credit exception policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A reviewer loses authorization after a recovery document is queued for view. Prevent both body and existence disclosure; old approval is not reused. Verify the credit exception policy result tracks its own scoped evidence; an unavailable owner result stays unresolved.
