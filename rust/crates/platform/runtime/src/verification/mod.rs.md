# Ownership

This file owns the verification module surface contract for Runtime `verification`. Planned Rust target `src/verification/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 1329. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `conformance`, `contract`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Approved fixtures and pinned runtime policy
   ↓
verification module surface
   ↓
Readiness and conformance
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible verification work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by pinned fixture seed, scenario revision and stable operation order. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use owned isolated inert fixtures and bounded shutdown; do not interact with unapproved real services.

# Errors

Use typed NotRun / Blocked / InvariantViolation / FixtureInvalid outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `fixture_ref`, `pin`, `scope`, `expected`, `observed`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-H](../../RUNTIME-ACCEPTANCE-147.md#d147-h) (NotRun). Compare explicit observed exact outcomes and separately verify current authorities, not just similar result counts. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1329) declares this planned module, not an active implementation. Extend [D147-H](../../RUNTIME-ACCEPTANCE-147.md#d147-h) using isolated synthetic fixtures only.

Publish independent fixture results for completed, blocked and NotRun lanes using their exact scoped manifest. Missing changed-input evidence cannot be inherited from an earlier baseline; documentation verification remains separate and produces no runtime activation.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
