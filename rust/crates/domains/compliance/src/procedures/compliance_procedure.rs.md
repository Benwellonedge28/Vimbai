<!-- Compliance Procedure; planned design only, no implementation claimed. -->

# Ownership

This file owns the compliance procedure contract for Compliance `procedures`. The planned target `src/procedures/compliance_procedure.rs` is declared in its pinned owner design, line 1156.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Attach compliance procedure to the exact procedures record, retain source edition and distinguish observation, approval and independent evidence.

# Integration

~~~text
approved control requirements and qualified observed tests
   ↓
Compliance Procedure
   ↓
reviewable control conclusions
~~~

# Scalability

No semantic limit is imposed on eligible compliance procedure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A control has zero sampled operations and, separately, a configured approved design. Operating effectiveness remains NotRun; configured threshold does not change missing evidence into pass. In the compliance procedure projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.


## Placement boundary clarification (NotRun)

A procedure catalogue records declared procedure identity, edition and review status. It neither executes the described procedure nor establishes control effectiveness.

File-specific proposed fixture (NotRun): Two fictional procedure versions P1 and P2 share a title; retain the earlier reviewed edition separately from a later unreviewed draft, without performing anything.
