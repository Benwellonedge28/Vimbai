# Ownership

This file owns the migration integrity boundary in Database adapter migration. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1902; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Verify exact plan and data mapping lineage before resuming or activating.

Reconciliation rule: Migration integrity record retains expected and observed stable identifiers, schema version and proof grade; matching aggregate counts alone are insufficient.

# Integration

```text
Versioned schema plan and pinned cut
   ↓
Database adapter migration/migration_integrity
   ↓
Compatible readers and activation gate
```

# Scalability

No semantic limit is imposed on eligible migration records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for migration ID, old/new revision, source cut, mapping, chunk progress and verification receipt. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

Historical named case `DB91-05` (NotRun), exact verified owner master line 4655; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Fake source and staged target each contain two records but one target stable ID differs; report mismatch and activation not qualified.

DB91-05 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.
