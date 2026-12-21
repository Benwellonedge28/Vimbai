# Ownership

This file owns the isolation module surface contract for Events `isolation`. The planned target `src/isolation/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1918.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1918; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Expose only declared child interfaces: `book_boundary.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_boundary.rs`, `personal_boundary.rs`, `platform_boundary.rs`, `resource_isolation_binding.rs`, `scoped_channel_registry.rs`, `scoped_consumer_checkpoint.rs`, `scoped_event_repository.rs`, `scoped_subscription_index.rs`, `tenant_boundary.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Event metadata isolation facade retains exact source tenant and Book reference and separately qualified reader scope, excluding denied record hints. Direct child contracts: `book_boundary.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_boundary.rs`, `personal_boundary.rs`, `platform_boundary.rs`, `resource_isolation_binding.rs`, `scoped_channel_registry.rs`, `scoped_consumer_checkpoint.rs`, `scoped_event_repository.rs`, `scoped_subscription_index.rs`, `tenant_boundary.rs`.

# Integration

```text
current scope and approved declarative filters
   ↓
isolation module surface
   ↓
authorized projection and access review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible isolation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock B1 has two authorized catalogue event IDs and B2 has one denied. Return only two B1 IDs and no B2 count.

Apply [H](../../EVENTS-ACCEPTANCE-156.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
