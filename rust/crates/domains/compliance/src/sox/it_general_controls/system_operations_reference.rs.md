<!-- System Operations Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the system operations reference contract for Compliance `sox/it_general_controls`. The pinned owner design declares `src/sox/it_general_controls/system_operations_reference.rs` at line 977.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Keep system operations reference exact under approved basis, edition and source, and return explicit missing or undefined status; never insert a default amount or unknown rate.

# Integration

~~~text
approved control requirements and qualified observed tests
   ↓
System Operations Reference
   ↓
reviewable control conclusions
~~~

# Scalability

No semantic limit is imposed on eligible system operations reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A control has zero sampled operations and, separately, a configured approved design. Operating effectiveness remains NotRun; configured threshold does not change missing evidence into pass. In the system operations reference projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
