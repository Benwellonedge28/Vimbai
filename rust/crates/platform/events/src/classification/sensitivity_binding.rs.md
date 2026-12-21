<!-- Sensitivity Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the sensitivity binding contract for Events `classification`. The pinned owner design declares `src/classification/sensitivity_binding.rs` at line 664.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Carry sensitivity binding with the exact qualified classification record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
approved producer and registered schema edition
   ↓
Sensitivity Binding
   ↓
qualified event intake
~~~

# Scalability

No semantic limit is imposed on eligible sensitivity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Same event is submitted twice with identical scoped identity/payload; one durable record. Replacing the payload under the same ID returns conflict; scope disagreement blocks admission without a broadcast. At this module boundary, assert: Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Carry sensitivity binding with the exact qualified classification record. Do not infer another scope, source revision or owner outcome.
