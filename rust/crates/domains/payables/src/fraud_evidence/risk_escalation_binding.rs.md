# Ownership

This file owns the risk escalation binding contract for Payables `fraud_evidence`. The planned target `src/fraud_evidence/risk_escalation_binding.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at pinned source line 2108.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Keep risk escalation binding documented as verified observation or advisory exposure with method, uncertainty and cutoff. It does not place trades or move funds.

Escalation transfers qualified review evidence metadata to authorized Risk records only, and must not be interpreted as risk finding, denial or financial authority.

# Integration

```text
current scoped policy editions and qualified owner evidence
   ↓
risk escalation binding
   ↓
approved decision and secure disclosure
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible risk escalation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Bind review item X1 to accepted Risk case R1 using shared scope and exact input revision; preserve both receipts. A transport acknowledgment without Risk case ID leaves escalation pending, and risk status does not change payable totals.

Original acceptance context: Apply [H](../../PAYABLES-ACCEPTANCE-159.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
