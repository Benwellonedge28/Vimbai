# Ownership

This file owns the proposed `milestones/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/milestones/mod.rs`.

Exact owner placement: `src/milestones/mod.rs`, pinned master line 1600.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Reached or delivered alone cannot be presented as accepted.

# Invariants

Export due, observed reached and evidence-backed accepted milestone states independently. Reached or delivered alone cannot be presented as accepted.

A milestone planned date is not accepted evidence and changes cannot retroactively qualify achieved status.

# Integration

```text
reviewed dates and evidence
   ↓
milestones/mod.rs
   ↓
Projects milestone reporting
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least EvidenceMissing / WrongEdition. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `milestone_id, criteria_revision, observed_at, acceptance_ref` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific proposed acceptance (NotRun): Planned date passed for M1 and owner proof absent. M1 remains unverified, while independent qualified proof for M2 affects M2 only.

Original acceptance context: See [R05](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r05). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
