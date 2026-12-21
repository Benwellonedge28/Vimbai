# Ownership

This file owns the incident binding contract for Payables `fraud_evidence`. The planned target `src/fraud_evidence/incident_binding.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at pinned source line 2109.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Carry incident binding with the exact named fraud evidence record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Bind approved administrative incident and payables evidence by immutable scoped references without merging records, adjudicating, or modifying originals.

# Integration

```text
current scoped policy editions and qualified owner evidence
   ↓
incident binding
   ↓
approved decision and secure disclosure
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible incident binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Attach expense E9/R1 to mock incident P7 under approved shared case scope. Attempts to reuse the link for revision R2 or another Book retain the former binding and return unresolved authority.

Original acceptance context: Apply [H](../../PAYABLES-ACCEPTANCE-159.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
