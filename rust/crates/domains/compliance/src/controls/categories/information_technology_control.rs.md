<!-- Information Technology Control; planned design only, no implementation claimed. -->

# Ownership

This file owns the information technology control contract for Compliance `controls/categories`. The pinned owner design declares `src/controls/categories/information_technology_control.rs` at line 879.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. For information technology control, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
approved control requirements and qualified observed tests
   ↓
Information Technology Control
   ↓
reviewable control conclusions
~~~

# Scalability

No semantic limit is imposed on eligible information technology control work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A control has zero sampled operations and, separately, a configured approved design. Operating effectiveness remains NotRun; configured threshold does not change missing evidence into pass. In the information technology control projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
