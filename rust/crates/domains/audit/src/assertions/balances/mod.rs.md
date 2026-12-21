<!-- Src Assertions Balances module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named balances module interfaces, including `classification.rs`, `completeness.rs`, `existence.rs`, `presentation.rs`, `rights_and_obligations.rs`, `valuation_and_allocation.rs`. The pinned owner design declares `src/assertions/balances/mod.rs` at line 808.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Expose only the mapped child interfaces from this root: `classification.rs`, `completeness.rs`, `existence.rs`, `presentation.rs`, `rights_and_obligations.rs`, `valuation_and_allocation.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `classification.rs`, `completeness.rs`, `existence.rs`, `presentation.rs`, `rights_and_obligations.rs`, `valuation_and_allocation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved assertion definitions and audit evidence
   ↓
Src Assertions Balances module boundary
   ↓
independently reviewable procedure outcomes
~~~

# Scalability

No semantic limit is imposed on eligible assertions / balances module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `NotRun`, `CriteriaUnavailable`, `InsufficientEvidence`, `ObservationMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun. In a synthetic composition fixture, import each previously qualified child (`classification.rs`, `completeness.rs`, `existence.rs`, `presentation.rs`, `rights_and_obligations.rs`, `valuation_and_allocation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
