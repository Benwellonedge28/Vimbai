<!-- Checkpoint Repository; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint repository boundary in Events checkpoints. The pinned owner design declares `src/checkpoints/checkpoint_repository.rs` at line 1259.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Write with compare-and-set against expected prior revision; conflicting writes require reloading authoritative state.

# Integration

~~~text
Contiguous qualified consumer outcomes
   ↓
Checkpoint Repository
   ↓
Durable cursor store and resumed consumer
~~~

# Scalability

No semantic limit is imposed on scoped checkpoints records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for scoped consumer, partition, generation, previous/current offset, schema and proof. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

**Proposed; NotRun.** Given Two workers race to advance the same checkpoint revision and one worker is fenced. Expected: At most the current qualified compare-and-set wins. Older worker does not advance or rewrite checkpoint. At this module boundary, assert: Write with compare-and-set against expected prior revision; conflicting writes require reloading authoritative state.
