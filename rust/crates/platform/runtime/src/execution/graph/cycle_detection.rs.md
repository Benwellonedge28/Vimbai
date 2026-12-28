# Ownership

This file owns the graph → cycle detection boundary within Runtime execution. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../../RUNTIME-DESIGN.md) line 449; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Detect a cycle before dispatch and return one deterministic witness selected by stable node and edge order.

Reconciliation rule: Cycle diagnostic retains exact graph revision and implicated node references independently of a completed task outcome.

# Integration

```text
Authorized workload descriptor
   ↓
Runtime execution/graph/cycle_detection
   ↓
Executor and durable outcome consumers
```

# Scalability

No semantic limit is imposed on workload graph size or submitted operations. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use scope, dependency order and stable operation ID. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the execution error vocabulary as applicable: UnsupportedGuarantee, DependencyBlocked, NotStarted, FailedBeforeEffect, OutcomeUnknown. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: scope, operation ID, descriptor revision, payload digest, attempt and typed outcome. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

Historical named case `IC88-02` (NotRun), verified [catalogue](../../../RUNTIME-DESIGN.md) line 2505.

File-specific proposed acceptance (NotRun): A mock graph cycle A-B-A records both identities and invalid classification; no task outcome inferred.

IC88-02, IC88-10: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
