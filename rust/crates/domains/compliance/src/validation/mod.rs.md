<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `applicability_validation.rs`, `assessment_validation.rs`, `consent_validation.rs`, `control_test_validation.rs`, `control_validation.rs`, `deficiency_validation.rs`, `evidence_validation.rs`, `exception_validation.rs`, `interpretation_validation.rs`, `obligation_validation.rs`, `privacy_request_validation.rs`, `regulation_validation.rs`, `remediation_validation.rs`, `requirement_validation.rs`, `rule_validation.rs`, `scope_validation.rs`, `submission_validation.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 2668.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `applicability_validation.rs`, `assessment_validation.rs`, `consent_validation.rs`, `control_test_validation.rs`, `control_validation.rs`, `deficiency_validation.rs`, `evidence_validation.rs`, `exception_validation.rs`, `interpretation_validation.rs`, `obligation_validation.rs`, `privacy_request_validation.rs`, `regulation_validation.rs`, `remediation_validation.rs`, `requirement_validation.rs`, `rule_validation.rs`, `scope_validation.rs`, `submission_validation.rs`, `validation_report.rs`. Importing them does not activate policy or perform an external action. Expose each previously verified child interface only in its declared role: `applicability_validation.rs`, `assessment_validation.rs`, `consent_validation.rs`, `control_test_validation.rs`, `control_validation.rs`, `deficiency_validation.rs`, `evidence_validation.rs`, `exception_validation.rs`, `interpretation_validation.rs`, `obligation_validation.rs`, `privacy_request_validation.rs`, `regulation_validation.rs`, `remediation_validation.rs`, `requirement_validation.rs`, `rule_validation.rs`, `scope_validation.rs`, `submission_validation.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved control requirements and qualified observed tests
   ↓
Src Validation module boundary
   ↓
reviewable control conclusions
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A control has zero sampled operations and, separately, a configured approved design. Operating effectiveness remains NotRun; configured threshold does not change missing evidence into pass. In a synthetic composition fixture, import each previously qualified child (`applicability_validation.rs`, `assessment_validation.rs`, `consent_validation.rs`, `control_test_validation.rs`, `control_validation.rs`, `deficiency_validation.rs`, `evidence_validation.rs`, `exception_validation.rs`, `interpretation_validation.rs`, `obligation_validation.rs`, `privacy_request_validation.rs`, `regulation_validation.rs`, `remediation_validation.rs`, `requirement_validation.rs`, `rule_validation.rs`, `scope_validation.rs`, `submission_validation.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
