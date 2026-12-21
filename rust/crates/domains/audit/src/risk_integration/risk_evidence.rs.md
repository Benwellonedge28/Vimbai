# Ownership

This file owns the risk evidence contract within Audit `risk_integration`. Planned target `src/risk_integration/risk_evidence.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 3168.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep materiality, risk flags and numerical thresholds separate from observed misstatements. Require reviewed method and exact currency basis. A risk/analytics/Intelligence signal is not a finding without evaluation, nor an authorized repair. Risk evidence retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

Risk-related evidence preserves approved model version, cutoff and Book scope. Same score alone does not prove identical evidence or an audit conclusion.

# Integration

```text
qualified assumptions, exact observations and methodology owners
   ↓
risk evidence
   ↓
materiality and risk review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible risk evidence inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MethodMissing`, `CurrencyMismatch`, `SourceUnverified`, `Inconclusive`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MethodEdition`, `BaseValueRef`, `ExactAmount`, `Currency`, `AssessmentId`, `UncertaintyRef`, `AssuranceStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Two forecasts report score 4 with different input revisions; accept only the declared eligible revision and keep unresolved audit simply as unresolved.

Original acceptance context: Apply [F](../../AUDIT-ACCEPTANCE-150.md#f) and check the risk evidence invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
