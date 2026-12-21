<!-- Missing Publication; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation → missing publication boundary in Events outbox. The pinned owner design declares `src/outbox/reconciliation/missing_publication.rs` at line 763.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Compare committed source stream and expected intent coverage; request independently traceable repair only for missing effects.

# Integration

~~~text
Authoritative transaction or committed-record feed
   ↓
Missing Publication
   ↓
Fenced publisher and reconciliation worker
~~~

# Scalability

No semantic limit is imposed on scoped outbox records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for outbox ID, source ID, sequence, content digest, owner epoch and proof reference. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

**Proposed; NotRun.** Given Lose the process between source commitment and broker response. Expected: If outbox intent committed atomically it remains recoverable. Query by original ID. If using separate stores, use verified source feed rather than claiming a shared commit. Observe this boundary separately: Compare committed source stream and expected intent coverage; request independently traceable repair only for missing effects.
