<!-- Src Quality module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named quality module interfaces, including `anomalies.rs`, `assessment.rs`, `completeness.rs`, `consistency.rs`, `coverage.rs`, `dimensions.rs`, `exceptions.rs`, `quality_policy.rs`, `quality_report.rs`, `reconciliation.rs`, `thresholds.rs`, `timeliness.rs`, `uniqueness.rs`, `validity.rs`. The pinned owner design declares `src/quality/mod.rs` at line 918.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. Expose the mapped local interfaces: `anomalies.rs`, `assessment.rs`, `completeness.rs`, `consistency.rs`, `coverage.rs`, `dimensions.rs`, `exceptions.rs`, `quality_policy.rs`, `quality_report.rs`, `reconciliation.rs`, `thresholds.rs`, `timeliness.rs`, `uniqueness.rs`, `validity.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `anomalies.rs`, `assessment.rs`, `completeness.rs`, `consistency.rs`, `coverage.rs`, `dimensions.rs`, `exceptions.rs`, `quality_policy.rs`, `quality_report.rs`, `reconciliation.rs`, `thresholds.rs`, `timeliness.rs`, `uniqueness.rs`, `validity.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved source and original versioned package
   ↓
Src Quality module boundary
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible quality module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two source codes with equal names refer to different jurisdictions. Keep stable distinct IDs and flag ambiguous lookup instead of conflating them. In a synthetic composition fixture, import each previously qualified child (`anomalies.rs`, `assessment.rs`, `completeness.rs`, `consistency.rs`, `coverage.rs`, `dimensions.rs`, `exceptions.rs`, `quality_policy.rs`, `quality_report.rs`, `reconciliation.rs`, `thresholds.rs`, `timeliness.rs`, `uniqueness.rs`, `validity.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
