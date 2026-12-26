# Ownership

This file owns the execution lease boundary within Runtime durable execution. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:610](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L610).

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Renew only matching generation and claimant; a timeout allows reconciliation, not unconditional effect duplication.

**File-specific invariant:** Durable execution record preserves original operation ref, supplied lease revision and owner receipt status. Lease loss/expiry does not prove effect rolled back or permit a replacement operation.

# Integration

```text
Effect intent, operation ID and scoped lease
   ↓
Runtime durable_execution/execution_lease
   ↓
Authoritative effect owner and reconciliation consumer
```

# Scalability

No semantic limit is imposed on durable operation count or history length. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use accepted durable sequence and verified owner state, not arrival order. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the durable execution error vocabulary as applicable: IdentityConflict, StaleEpoch, PendingResolution, ConflictingEvidence. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: operation ID, scope, digest, attempt, owner epoch, checkpoint and typed receipt reference. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

IC88-05: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

**File-specific proposed acceptance (NotRun):** Toy operation O1 lease observation Expired, owner receipt Unknown, preserve original identity and unresolved outcome pending qualified owner evidence with no dispatch.

Original acceptance trace: `IC88-05`. This is design qualification only; execution and owner acceptance remain NotRun.
