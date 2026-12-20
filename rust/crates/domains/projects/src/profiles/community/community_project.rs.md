<!-- Community Project; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `profiles/community/community_project.rs` boundary inside Projects. Its corresponding implementation path is `src/profiles/community/community_project.rs`. The planned target `src/profiles/community/community_project.rs` is declared in its pinned owner design, line 689.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Defaults may reduce presentation complexity, not authority or integrity.

# Invariants

Track delegated community roles and restricted purpose; contributions do not become individual Book funds. Defaults may reduce presentation complexity, not authority or integrity.

# Integration

~~~text
explicit profile registry and applicable Book capabilities
   ↓
Community Project
   ↓
Projects configuration and activation
~~~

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

**Proposed; NotRun.** Original suite case: Load a valid household configuration and an unmapped Hustle Book capability. Household proceeds under its scoped grants; Hustle returns explicit missing binding rather than inheriting Personal or Sole Trader privileges. Preserve prior Book identities. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Track delegated community roles and restricted purpose; contributions do not become individual Book funds.
