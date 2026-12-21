# Ownership

This file owns the contribution policy contract for Partnerships `policies/groups`. The planned target `src/policies/groups/contribution_policy.rs` appears in the [pinned master](../../../PARTNERSHIPS-DESIGN.md) at source line 2245.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. For contribution policy, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible.

Policy references are pinned to the original effective edition, while actual contribution evidence is independent.

# Integration

```text
accepted agreement edition and verified party roles
   ↓
contribution policy
   ↓
partnership registry and authority review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible contribution policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A contribution observation references edition C1 after C2 supersedes it; its reference remains C1 and no receipt is fabricated.

Apply [P01](../../../PARTNERSHIPS-ACCEPTANCE-165.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
