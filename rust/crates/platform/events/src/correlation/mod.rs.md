# Ownership

This file owns the correlation module surface contract for Events `correlation`. The planned target `src/correlation/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2379.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Expose only declared child interfaces: `causation_reference.rs`, `correlation_context.rs`, `correlation_identity.rs`, `correlation_query.rs`, `correlation_verification.rs`, `derived_event_reference.rs`, `operation_reference.rs`, `parent_event_reference.rs`, `trace_context_binding.rs`, `workflow_reference.rs`. Import does not render, publish, transmit or grant access.

Correlation metadata groups records but cannot collapse distinct original event identities into one observation.

# Integration

```text
approved producer and registered schema edition
   ↓
correlation module surface
   ↓
qualified event intake
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible correlation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Events E1 and E2 share correlation C but both remain visible; E1's owner evidence cannot qualify E2.

Apply [A](../../EVENTS-ACCEPTANCE-156.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
