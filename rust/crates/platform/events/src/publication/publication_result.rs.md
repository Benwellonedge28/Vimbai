<!-- Publication Result; planned design only, no implementation claimed. -->

# Ownership

This file owns the publication result boundary in Events publication. Its planned source is listed in the [owning master](../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there. The pinned owner design declares `src/publication/publication_result.rs` at line 695.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Return committed publication, deferred, rejected or unknown with distinct evidence; never include a synthetic delivery count.

# Integration

~~~text
Authoritative recorded event candidate
   ↓
Publication Result
   ↓
Events store and producer resolution client
~~~

# Scalability

No semantic limit is imposed on scoped publication records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for publication ID, scope, source operation, semantic digest, schema revision, accepted source reference. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

**Proposed; NotRun.** Given Submit one committed source event twice with the same key and digest, then submit changed content with that key. Expected: Return the first publication receipt twice; changed content yields conflict and the logical event count remains one. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
