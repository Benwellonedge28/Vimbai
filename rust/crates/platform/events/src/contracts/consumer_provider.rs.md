# Ownership

This file owns the consumer provider contract for Events `contracts`. The planned target `src/contracts/consumer_provider.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 444.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Keep consumer provider pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

Consumer provider metadata retains the provider reference and its source edition separately from observed processing evidence.

# Integration

```text
approved producer and registered schema edition
   ↓
consumer provider
   ↓
qualified event intake
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible consumer provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic provider descriptor C declares version 2 but no handler record; the metadata remains version 2 and processing stays unknown.

Apply [A](../../EVENTS-ACCEPTANCE-156.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
