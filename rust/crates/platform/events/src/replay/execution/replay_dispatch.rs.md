<!-- Replay Dispatch; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution → replay dispatch boundary in Events replay. The pinned owner design declares `src/replay/execution/replay_dispatch.rs` at line 1312.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Send to isolated projection by default; require original-key owner checks for explicitly authorized effects.

# Integration

~~~text
Authorized historical selection and retained event records
   ↓
Replay Dispatch
   ↓
Rebuild projection or explicitly qualified replay consumer
~~~

# Scalability

No semantic limit is imposed on scoped replay records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for replay ID, immutable selection cut, source schema, cursor, projection generation and gap. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

**Proposed; NotRun.** Given Replay a historical payroll event into a rebuilt projection and remove one source segment. Expected: No payment, email or ledger write is emitted. Missing coverage remains visible and cutover fails. At this module boundary, assert: Send to isolated projection by default; require original-key owner checks for explicitly authorized effects.
