<!-- Envelopes / operation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped operation reference administrative record or status rule. Validate operation reference against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Validate operation reference against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
approved producer and registered schema edition
   ↓
Envelopes / operation reference
   ↓
Authorized internal review or read-only status consumer; source context: qualified event intake
~~~

# Scalability

No semantic limit is imposed on eligible operation reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Validate operation reference against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
