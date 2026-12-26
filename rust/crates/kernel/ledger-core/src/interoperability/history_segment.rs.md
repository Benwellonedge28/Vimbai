> **Do not create this Rust file.** `src/distributed_contracts/replication/segment_contract.rs` does this job ([specification](../distributed_contracts/replication/segment_contract.rs.md)). Every requirement below applies there. Reason:
> [LEDGER-DESIGN.md](../../LEDGER-DESIGN.md), "How the two halves fit together".

<!-- History Segment owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `interoperability/history_segment` contract for staged migration verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/interoperability/history_segment.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/interoperability/history_segment.rs` at line 1528.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Represent elements in authoritative recording order with expected preceding reference and coverage boundary. Valid container format never establishes exact semantic equivalence or permission.

# Integration

~~~text
authorized versioned portable records and immutable owner mappings
   ↓
History Segment owner evidence
   ↓
staged migration verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped interoperability work. Parse incrementally under explicit budgets and never write active data while inspecting. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Parse incrementally under explicit budgets and never write active data while inspecting. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedFormat, IdentityCollision, LossyConversion. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with FormatVersion, ScopedIdentity, ExactFields, RelationshipMap, DeclaredCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Portable record decodes to USD 123456789012345678901.550001, but its mapped scope or original journal link differs. Expected: Exact amount round-trips; migration equivalence fails and no live import is approved from parse success. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
