<!-- Src Appraisal Comparison module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named comparison module interfaces, including `decision_evidence.rs`, `incremental_analysis.rs`, `independent_projects.rs`, `mutually_exclusive_projects.rs`, `ranking.rs`, `unequal_lifetimes.rs`. The pinned owner design declares `src/appraisal/comparison/mod.rs` at line 850.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Commercial and nonfinancial assumptions remain versioned and explainable. Never synthesize rates or reinterpret an advisory decision as recognized value or regulatory approval. Expose only the mapped local interfaces: `decision_evidence.rs`, `incremental_analysis.rs`, `independent_projects.rs`, `mutually_exclusive_projects.rs`, `ranking.rs`, `unequal_lifetimes.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `decision_evidence.rs`, `incremental_analysis.rs`, `independent_projects.rs`, `mutually_exclusive_projects.rs`, `ranking.rs`, `unequal_lifetimes.rs`. Importing the group dispatches no work.

# Integration

~~~text
dated cash-flow assumptions and qualified reference observations
   ↓
Src Appraisal Comparison module boundary
   ↓
decision review, never an execution adapter
~~~

# Scalability

No semantic limit is imposed on eligible appraisal / comparison module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AssumptionsIncomplete`, `FundingUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_revision`, `valuation_basis`, `assumption_ref`, `risk_status`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. In a synthetic composition fixture, import each previously qualified child (`decision_evidence.rs`, `incremental_analysis.rs`, `independent_projects.rs`, `mutually_exclusive_projects.rs`, `ranking.rs`, `unequal_lifetimes.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
