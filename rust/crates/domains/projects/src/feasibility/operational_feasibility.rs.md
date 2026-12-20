<!-- Operational Feasibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `feasibility/operational_feasibility.rs` boundary inside Projects. Its corresponding implementation path is `src/feasibility/operational_feasibility.rs`. The planned target `src/feasibility/operational_feasibility.rs` is declared in its pinned owner design, line 745.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. An unknown mandatory requirement blocks qualification; preserve draft scenario.

# Invariants

Check available operating capacity, support and coordination constraints separately from expected demand. An unknown mandatory requirement blocks qualification; preserve draft scenario.

# Integration

~~~text
reviewed constraints and competent authorities
   ↓
Operational Feasibility
   ↓
Projects feasibility reviewers
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least MissingRequirement / BasisMismatch. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `case_edition, alternative_id, requirement_ref, result, evidence_ref` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Original suite case: One business-case alternative has an expected better payback and missing required approval. Keep comparative estimates and conditional feasibility, with no spend, approval or funding outcome. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Check available operating capacity, support and coordination constraints separately from expected demand.
