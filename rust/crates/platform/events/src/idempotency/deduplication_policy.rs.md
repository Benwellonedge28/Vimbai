# Ownership

This file owns the deduplication policy boundary in Events idempotency. Its planned source is listed in the [owning master](../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1240](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1240).

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Version retention by guarantee and offline horizon; refuse stronger guarantees when required coverage cannot be maintained.

**File-specific invariant:** Declared policy profile metadata preserves exact revision and observation labels without actually suppressing messages. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
Scoped event/attempt identities and semantic digest
   ↓
events/idempotency/deduplication_policy
   ↓
Publication, delivery and consumer owners
```

# Scalability

No semantic limit is imposed on scoped idempotency records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for key kind, qualified scope, payload digest, record revision and expiry authority. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

EV89-06 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.

**File-specific proposed acceptance (NotRun):** P1/v1 and P1/v2 distinct declared type labels; no duplicate evidence and no deletion.

Original acceptance trace: `EV89-06`. This is design qualification only; execution and owner acceptance remain NotRun.
