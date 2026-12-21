# Ownership

This file owns the proposed `feasibility/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/feasibility/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 741; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. An unknown mandatory requirement blocks qualification; preserve draft scenario.

# Invariants

Expose feasibility evaluation without taking authority over technical, financial or legal decisions. An unknown mandatory requirement blocks qualification; preserve draft scenario.

Reconciliation rule: A feasibility report retains unknown mandatory criterion status separately from passed criteria; passing optional criteria cannot override the unknown. Explicit child contracts: `alternatives.rs`, `assumptions.rs`, `commercial_feasibility_reference.rs`, `constraints.rs`, `environmental_feasibility_reference.rs`, `feasibility_case.rs`, `feasibility_outcome.rs`, `feasibility_requirement.rs`, `financial_feasibility_reference.rs`, `legal_feasibility_reference.rs`, `operational_feasibility.rs`, `resource_feasibility.rs`, `risk_assessment_reference.rs`, `schedule_feasibility.rs`, `social_feasibility_reference.rs`, `technical_feasibility.rs`.

# Integration

```text
reviewed constraints and competent authorities
   ↓
feasibility/mod.rs
   ↓
Projects feasibility reviewers
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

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

File-specific acceptance (NotRun): Given mandatory M unknown and optional O passed, the report remains unqualified while retaining both results and original scenario ID.

See [R03](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r03). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
