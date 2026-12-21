<!-- Stakeholder Interest; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `stakeholders/stakeholder_interest.rs` boundary inside Projects. Its corresponding implementation path is `src/stakeholders/stakeholder_interest.rs`. The planned target `src/stakeholders/stakeholder_interest.rs` is declared in its pinned owner design, line 832.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Participation and an authorized decision are separate facts.

# Invariants

Preserve interest and dates with restricted visibility; interest does not confer authority. Participation and an authorized decision are separate facts.

# Integration

~~~text
authorized scoped party and participation records
   ↓
Stakeholder Interest
   ↓
Projects review and stakeholder view
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least DisclosureDenied / EvidenceMissing. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `party_ref, role_edition, purpose, coverage_cut` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Original suite case: Record attendance and a proposed mitigation; no official consultation decision or residual risk reduction is inferred. Denied readers cannot retrieve identifiers from error payloads or totals. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Preserve interest and dates with restricted visibility; interest does not confer authority.
