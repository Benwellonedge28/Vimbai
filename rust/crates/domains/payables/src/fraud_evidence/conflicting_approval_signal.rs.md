# Ownership

This file owns the conflicting approval signal contract for Payables `fraud_evidence`. The planned target `src/fraud_evidence/conflicting_approval_signal.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at pinned source line 2104.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Qualify conflicting approval signal against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals.

Competing internal approval records for the same expense edition remain individually visible, and disagreement precludes a qualified decision until an owner explicitly resolves it.

# Integration

```text
current scoped policy editions and qualified owner evidence
   ↓
conflicting approval signal
   ↓
approved decision and secure disclosure
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible conflicting approval signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Attach conflicting approved and refused mock decisions for expense E1/R2 under matching scope. Present a Conflict signal with both references and no recognized expense, cash event, or inferred reviewer decision.

Original acceptance context: Apply [H](../../PAYABLES-ACCEPTANCE-159.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
