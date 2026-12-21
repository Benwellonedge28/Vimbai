# Ownership

This file owns the enforcement action contract for Compliance `enforcement`. The planned target `src/enforcement/enforcement_action.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1972.

Exact planned placement: [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1972; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

An allegation, recommendation, assigned correction, control implementation and independent verification are different. No autonomous punitive action, contact or change in user's financial/legal/employee status. Report protected case metadata only within scope. Attach enforcement action to the exact enforcement record, retain source edition and distinguish observation, approval and independent evidence.

Reconciliation rule: An enforcement event register stores independently supplied action and document references as archival metadata; does not create or classify an enforcement action.

# Integration

```text
qualified raised issues and supervised reviewed actions
   ↓
enforcement action
   ↓
case history, independent retest and governance
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible enforcement action work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewRequired`, `RemediationUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CaseId`, `FindingRef`, `Scope`, `OwnerRef`, `ActionRevision`, `RetestRef`, `ReviewEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record toy case E1 with issuer reference I1 and action memorandum A2, but outcome absent; return both identifiers and outcome missing.

Apply [M](../../COMPLIANCE-ACCEPTANCE-162.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
