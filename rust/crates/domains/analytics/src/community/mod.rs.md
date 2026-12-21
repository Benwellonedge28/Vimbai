<!-- Src Community module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named community module interfaces, including `assistance_programme_analysis.rs`, `community_financial_profile.rs`, `community_fund_performance.rs`, `community_growth.rs`, `community_performance.rs`, `community_project_performance.rs`, `community_sustainability.rs`, `contribution_analysis.rs`, `membership_participation.rs`, `resource_distribution.rs`. The pinned owner design declares `src/community/mod.rs` at line 2336.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Qualify denominator, source, time basis and scope for the named metric. Respect sector evidence and approved disclosure; role eligibility and data access are distinct. Missing sector data is not measured zero, and recommendations are not a legal or accounting determination. Expose these mapped children: `assistance_programme_analysis.rs`, `community_financial_profile.rs`, `community_fund_performance.rs`, `community_growth.rs`, `community_performance.rs`, `community_project_performance.rs`, `community_sustainability.rs`, `contribution_analysis.rs`, `membership_participation.rs`, `resource_distribution.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `assistance_programme_analysis.rs`, `community_financial_profile.rs`, `community_fund_performance.rs`, `community_growth.rs`, `community_performance.rs`, `community_project_performance.rs`, `community_sustainability.rs`, `contribution_analysis.rs`, `membership_participation.rs`, `resource_distribution.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified operational or sector evidence
   ↓
Src Community module boundary
   ↓
scoped measurements and reviewers
~~~

# Scalability

No semantic limit is imposed on eligible community module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceUnavailable`, `PopulationMismatch`, `ScopeRestricted`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectRef`, `PopulationRef`, `MetricEdition`, `Unit`, `Period`, `SourceEvidence`, `DisclosureStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Two time periods use different eligible cohorts; do not publish a growth comparison until comparable cohorts are defined. A missing meter reading is unresolved even when other sites report zero. In a synthetic composition fixture, import each previously qualified child (`assistance_programme_analysis.rs`, `community_financial_profile.rs`, `community_fund_performance.rs`, `community_growth.rs`, `community_performance.rs`, `community_project_performance.rs`, `community_sustainability.rs`, `contribution_analysis.rs`, `membership_participation.rs`, `resource_distribution.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
