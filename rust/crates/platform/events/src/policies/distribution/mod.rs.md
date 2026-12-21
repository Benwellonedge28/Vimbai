# Ownership

This file owns the policies / distribution module surface contract for Events `policies/distribution`. The planned target `src/policies/distribution/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 2685.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:2685](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L2685).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Expose only declared child interfaces: `acknowledgement_policy.rs`, `delivery_policy.rs`, `priority_policy.rs`, `retry_policy.rs`, `routing_policy.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: acknowledgement_policy.rs, delivery_policy.rs, priority_policy.rs, retry_policy.rs, routing_policy.rs. Distribution-policy catalogue preserves declared mode, retry and routing profile references, not destination selection or actual delivery. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `acknowledgement_policy.rs.md`, `delivery_policy.rs.md`, `priority_policy.rs.md`, `retry_policy.rs.md`, `routing_policy.rs.md`.

# Integration

```text
current scope and approved declarative filters
   ↓
policies / distribution module surface
   ↓
authorized projection and access review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible policies / distribution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../../EVENTS-ACCEPTANCE-156.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic policy reference has routing profile R1 and retry profile R2; neither creates an observation or actual route.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
