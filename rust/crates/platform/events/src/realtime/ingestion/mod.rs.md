# Ownership

This file owns the realtime / ingestion module surface contract for Events `realtime/ingestion`. The planned target `src/realtime/ingestion/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1435.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1435](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1435).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Expose only declared child interfaces: `duplicate_suppression.rs`, `envelope_normalisation.rs`, `realtime_ingestion.rs`, `scope_verification.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly duplicate_suppression.rs, envelope_normalisation.rs, realtime_ingestion.rs, scope_verification.rs. Ingestion/evidence metadata distinguishes original source and reported receipt, not business application or processing. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `duplicate_suppression.rs.md`, `envelope_normalisation.rs.md`, `realtime_ingestion.rs.md`, `scope_verification.rs.md`.

# Integration

```text
authorized connection and qualified scoped stream
   ↓
realtime / ingestion module surface
   ↓
live client messages and bounded catch-up
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible realtime / ingestion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../../EVENTS-ACCEPTANCE-156.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** E1 ingested label but application unknown, no new processing.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
