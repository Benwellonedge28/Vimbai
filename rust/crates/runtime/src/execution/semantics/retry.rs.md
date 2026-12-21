# Ownership

This file owns the semantics → retry boundary within Runtime execution. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../../RUNTIME-DESIGN.md) line 442; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Classify errors before scheduling retries; re-resolve uncertain sends before considering redispatch and reuse their original key.

Reconciliation rule: Attempt observations retain original operation ID and distinct attempt identifiers; a later attempt cannot rewrite earlier observed outcome.

# Integration

```text
Authorized workload descriptor
   ↓
Runtime execution/semantics/retry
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

File-specific proposed acceptance (NotRun): A sample operation contains two attempt observations and no outcome; return both attempts and unknown outcome.

IC88-02, IC88-11, IC88-16: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
