<!-- Src Control Testing Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src control testing evaluation module surface and declared child composition, including `design_effectiveness.rs`, `exception_evaluation.rs`, `operating_effectiveness.rs`, `test_conclusion.rs`, `test_evidence.rs`, `test_limitation.rs`. The pinned owner design declares `src/control_testing/evaluation/mod.rs` at line 937.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `design_effectiveness.rs`, `exception_evaluation.rs`, `operating_effectiveness.rs`, `test_conclusion.rs`, `test_evidence.rs`, `test_limitation.rs`. Importing them does not activate policy or perform an external action. Keep the previously verified interfaces `design_effectiveness.rs`, `exception_evaluation.rs`, `operating_effectiveness.rs`, `test_conclusion.rs`, `test_evidence.rs`, `test_limitation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved control requirements and qualified observed tests
   ↓
Src Control Testing Evaluation composition boundary
   ↓
reviewable control conclusions
~~~

# Scalability

No semantic limit is imposed on eligible control testing / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A control has zero sampled operations and, separately, a configured approved design. Operating effectiveness remains NotRun; configured threshold does not change missing evidence into pass. Exercise the composition with the verified neighboring interfaces `design_effectiveness.rs`, `exception_evaluation.rs`, `operating_effectiveness.rs`, `test_conclusion.rs`, `test_evidence.rs`, `test_limitation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
