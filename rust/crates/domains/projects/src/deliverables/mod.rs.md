# Ownership

This file owns the proposed `deliverables/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/deliverables/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 1619; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Shipment, observed delivery and accepted contractual quantity remain separate.

# Invariants

Expose versioned deliverables and acceptance decisions without implying invoice, payout or shipment. Shipment, observed delivery and accepted contractual quantity remain separate.

Reconciliation rule: Preserve deliverable revision, observation and acceptance identities separately when revisions share the same label. Explicit child contracts: `acceptance.rs`, `acceptance_criteria.rs`, `completion.rs`, `deliverable.rs`, `deliverable_register.rs`, `deliverable_requirement.rs`, `deliverable_version.rs`, `document_reference.rs`, `inspection_reference.rs`, `rejection.rs`, `responsible_party_reference.rs`, `rework_request.rs`, `submission.rs`.

# Integration

```text
versioned deliverable and acceptance owner
   ↓
deliverables/mod.rs
   ↓
Projects and contract views
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least EvidenceMissing / RevisionConflict. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `deliverable_id, reviewed_revision, accepted_quantity, unit` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific acceptance (NotRun): Given D rev 1 accepted and rev 2 submitted under the same title, expose rev 1 accepted and rev 2 pending rather than inheriting acceptance.

See [R05](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r05). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
