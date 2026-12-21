<!-- Receivables receivable adjustment approval contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the receivable adjustment approval contract for Receivables `approvals`. The planned target `src/approvals/receivable_adjustment_approval.rs` appears in the pinned master at source line 2359.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Qualify receivable adjustment approval against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals.

# Integration

~~~text
authorized policy and qualified source evidence
   ↓
Receivables receivable adjustment approval contract
   ↓
least-privilege controls and independent review
~~~

# Scalability

No semantic limit is imposed on eligible receivable adjustment approval work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A reviewer loses authorization after a recovery document is queued for view. Prevent both body and existence disclosure; old approval is not reused. Verify the receivable adjustment approval result tracks its own scoped evidence; an unavailable owner result stays unresolved.
