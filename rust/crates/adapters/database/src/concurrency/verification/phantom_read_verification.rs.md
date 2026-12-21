<!-- Phantom Read Verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the phantom read verification boundary in Database adapter concurrency. Planned in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/concurrency/verification/phantom_read_verification.rs` at line 1422.

# Does not own

This file does not own Book authority, financial recognition, Ledger Core posting rules, provider policy, or Runtime scheduling.

# Invariants

Test stable selection during concurrent inserts; reject capability claims not borne out.

# Integration

~~~text
Authorized conditional mutation
   ↓
Phantom Read Verification
   ↓
Fenced transaction and conflict resolver
~~~

# Scalability

No semantic limit is imposed on eligible concurrency records. Reserve bounded memory, work and storage by scope and continue from a verified checkpoint when constrained.

# Determinism

Pin policy, selection, generation and established source order. Wall time, response order and ephemeral attempt ID cannot replace owner evidence.

# Resource safety

Use Safe Rust with scoped native tasks. Reserve bytes before decode, release permits once, and perform external waits outside mutation locks. Logs must not preserve private payloads.

# Errors

Distinguish scope refusal, stale generation, identity conflict, missing coverage, and unresolved outcome. Do not replace unknown outcomes with success or fresh effects.

# Serialization

Use versioned records for Book, protected resource, expected revision, lease generation and outcome. Absent evidence and known negative evidence are separate states. Preserve exact identities across migration.

# Testing

**Proposed; NotRun.** Given Two writers use the same expected revision and stale lease holder retries. Expected: At most one conditional update succeeds; stale fencing epoch cannot write. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
