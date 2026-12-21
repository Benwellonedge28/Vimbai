# Ownership

This file owns the redelivery validation boundary in Webhooks redelivery. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1344](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1344).

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Revalidate current destination scope, event availability and disclosure; historical approval never restores revoked scope.

**File-specific invariant:** A redelivery request with missing matching original outcome or current owner qualification stays blocked. Prior transport failure alone does not authorize replay.

# Integration

```text
Authorized remediation and original logical delivery
   ↓
webhooks/redelivery/redelivery_validation
   ↓
Scoped sender and audit observer
```

# Scalability

No semantic limit is imposed on scoped redelivery records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for request, original delivery, current destination revision, generation and approval reference. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

EV89-13 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.

**File-specific proposed acceptance (NotRun):** Toy redelivery request R references original D but current qualification absent. Return blocked and preserve original D; no attempt emitted.

Original acceptance trace: `EV89-13`. This is design qualification only; execution and owner acceptance remain NotRun.
