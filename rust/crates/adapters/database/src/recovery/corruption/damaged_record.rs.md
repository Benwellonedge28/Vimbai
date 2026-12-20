<!-- Damaged Record; planned design only, no implementation claimed. -->

# Ownership

This file owns the damaged record boundary in Database adapter recovery. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/recovery/corruption/damaged_record.rs` at line 2370.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Preserve evidence and immutable known version while isolating suspect bytes.

# Integration

~~~text
Pending effects and qualified data lineage
   ↓
Damaged Record
   ↓
Recovery coordinator and owner evidence
~~~

# Scalability

No semantic limit is imposed on eligible recovery records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for recovery ID, proof cut, original key, store generation and activation evidence. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Rebuild a damaged projection after missing one source interval. Expected: Do not emit effects or mark complete; preserve gap and old pointer. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
