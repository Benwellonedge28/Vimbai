<!-- Dispute Evidence evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the dispute evidence contract for Compliance `enforcement`. The pinned owner design declares `src/enforcement/dispute_evidence.rs` at line 1998.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

An allegation, recommendation, assigned correction, control implementation and independent verification are different. No autonomous punitive action, contact or change in user's financial/legal/employee status. Report protected case metadata only within scope. For dispute evidence, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
qualified raised issues and supervised reviewed actions
   ↓
Dispute Evidence evidence boundary
   ↓
case history, independent retest and governance
~~~

# Scalability

No semantic limit is imposed on eligible dispute evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewRequired`, `RemediationUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CaseId`, `FindingRef`, `Scope`, `OwnerRef`, `ActionRevision`, `RetestRef`, `ReviewEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Management records a correction as done, but independent retest still fails. Keep the issue open; no automatic punitive decision or false closure. At the dispute evidence boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For dispute evidence, require qualified source, scope, method, cutoff and completeness. Compare source result, not an inferred write.
