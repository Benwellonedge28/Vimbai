<!-- Inbox Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the inbox reconciliation boundary in Events inbox. The pinned owner design declares `src/inbox/inbox_reconciliation.rs` at line 1228.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Compare stored effect evidence with original digest and authoritative receipts, not merely existence of an inbox row.

# Integration

~~~text
Authorized consumer and redelivered event
   ↓
Inbox Reconciliation
   ↓
Consumer-owned effect transaction and checkpoint
~~~

# Scalability

No semantic limit is imposed on scoped inbox records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for consumer ID, scoped event ID, payload digest, claim revision and owner receipt. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

**Proposed; NotRun.** Given Crash a consumer after effect commit and before checkpoint; redeliver the same event. Expected: Resolve stable effect key, advance checkpoint once and do not apply the business effect twice. Changed digest is quarantined. At this module boundary, assert: Compare stored effect evidence with original digest and authoritative receipts, not merely existence of an inbox row.
