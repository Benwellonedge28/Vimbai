<!-- Contracts / checkpoint provider; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint provider contract for Events `contracts`. The planned target `src/contracts/checkpoint_provider.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 449.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Keep checkpoint provider pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
approved producer and registered schema edition
   ↓
Contracts / checkpoint provider
   ↓
qualified event intake
~~~

# Scalability

No semantic limit is imposed on eligible checkpoint provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/contracts/checkpoint_provider.rs, use an isolated fixture for this contract: Keep checkpoint provider pinned to authorized edition, recipient scope and original operation. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
