<!-- Payables recognition binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recognition binding contract for Payables `policies/obligations`. The planned target `src/policies/obligations/recognition_binding.rs` appears in the pinned master at source line 2502.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Carry recognition binding with the exact named policies / obligations record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
current scoped policy editions and qualified owner evidence
   ↓
Payables recognition binding contract
   ↓
approved decision and secure disclosure
~~~

# Scalability

No semantic limit is imposed on eligible recognition binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. Verify the recognition binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
