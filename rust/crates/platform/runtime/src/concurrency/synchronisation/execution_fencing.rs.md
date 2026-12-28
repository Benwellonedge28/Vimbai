# Ownership

This file owns the synchronisation → execution fencing boundary within Runtime concurrency. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:524](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L524).

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Pass the current owner epoch through the effect boundary; the receiver must reject stale epochs atomically.

**File-specific invariant:** A cancellation/fencing observation preserves original task identity and supplied stop disposition; a cancelled parent cannot qualify new writes after stop and cannot treat reservation release as owner rollback.

# Integration

```text
Admitted work and scoped capacity claims
   ↓
Runtime concurrency/synchronisation/execution_fencing
   ↓
Native executors and scope owners
```

# Scalability

No semantic limit is imposed on number of legal task scopes or independent work items. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use stable resource ranks and explicit generation. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the concurrency error vocabulary as applicable: ScopeClosed, PermitUnavailable, StaleGeneration, CancellationPending. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: scope/child ID, resource key, coordination generation and cancellation phase; native handles are process-local. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

IC88-01: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

**File-specific proposed acceptance (NotRun):** Inert parent-cancellation fixture has tasks T1 joined and T2 waiting with stop observed, reservation coverage incomplete. Expected no new write marker and unresolved release until owner report; unrelated synthetic sibling retains its own completion grade.

Original acceptance trace: `IC88-01`. This is design qualification only; execution and owner acceptance remain NotRun.
