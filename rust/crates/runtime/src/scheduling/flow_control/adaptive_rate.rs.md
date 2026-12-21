# Ownership

This file owns the flow control → adaptive rate boundary within Runtime scheduling. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 568; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Version control parameters and cap rate changes to policy; adaptations alter timing, not business ordering guarantees.

Reconciliation rule: A policy-versioned timing adaptation does not reorder equal-priority accepted jobs.

# Integration

```text
Versioned workload demand and capacity snapshot
   ↓
Runtime scheduling/flow_control/adaptive_rate
   ↓
Scoped executor admission and dispatch
```

# Scalability

No semantic limit is imposed on legitimate workload count or periods of operation. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use policy revision and monotonic eligible sequence within equal priority. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the scheduling error vocabulary as applicable: NotEligible, CapacityUnavailable, DeadlineElapsed, UnsupportedClass. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: scope, class, policy revision, demand in explicit units, not-before and deadline semantics. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

File-specific proposed acceptance (NotRun): Two equal-priority text-export jobs A then B survive a permitted rate adjustment; A remains first.

IC88-03: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
