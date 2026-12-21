<!-- Judgemental Misstatement; planned design only, no implementation claimed. -->

# Ownership

This file owns the judgemental misstatement contract within Audit `misstatements`. Planned target `src/misstatements/judgemental_misstatement.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2452. The pinned owner design declares `src/misstatements/judgemental_misstatement.rs` at line 2452.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep materiality, risk flags and numerical thresholds separate from observed misstatements. Require reviewed method and exact currency basis. A risk/analytics/Intelligence signal is not a finding without evaluation, nor an authorized repair. Keep the judgemental misstatement value attached to the qualified misstatements work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
qualified assumptions, exact observations and methodology owners
   ↓
Judgemental Misstatement
   ↓
materiality and risk review
~~~

# Scalability

No semantic limit is imposed on eligible judgemental misstatement inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MethodMissing`, `CurrencyMismatch`, `SourceUnverified`, `Inconclusive`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MethodEdition`, `BaseValueRef`, `ExactAmount`, `Currency`, `AssessmentId`, `UncertaintyRef`, `AssuranceStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two flagged items total USD 600 in the fixture, but only one USD 400 item is a supported misstatement. Report USD 400 confirmed and USD 200 unverified, not USD 600 confirmed. In the judgemental misstatement projection verify: Keep materiality, risk flags and numerical thresholds separate from observed misstatements. No owner state changes when inspecting the result.
