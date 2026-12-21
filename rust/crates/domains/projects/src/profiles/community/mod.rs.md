# Ownership

This file owns the proposed `profiles/community/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/profiles/community/mod.rs`.


Exact planned placement: [pinned master](../../../PROJECTS-DESIGN.md) at source line 688; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Defaults may reduce presentation complexity, not authority or integrity.

# Invariants

Expose community defaults while keeping fund authority and scope independent. Defaults may reduce presentation complexity, not authority or integrity.

Reconciliation rule: Community profile shows contributions as owner-reported references and does not convert pledged commitments into funds available. Explicit child contracts: `community_project.rs`.

# Integration

```text
explicit profile registry and applicable Book capabilities
   ↓
profiles/community/mod.rs
   ↓
Projects configuration and activation
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least UnsupportedProfile / MissingBinding. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `profile_id, profile_revision, book_type, capability_refs` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific acceptance (NotRun): Given volunteer project P with USD50 pledged and no receipt, community view shows pledge USD50 and funds unknown, not received.

See [R08](../../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r08). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
