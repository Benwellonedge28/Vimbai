<!-- Partition Binding typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the partition binding contract for Events `transports/streaming`. The pinned owner design declares `src/transports/streaming/partition_binding.rs` at line 1405.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Carry partition binding with the exact qualified transports / streaming record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
authorized dispatch intent and configured provider bindings
   ↓
Partition Binding typed evidence
   ↓
transport attempt and independent consumer receipt review
~~~

# Scalability

No semantic limit is imposed on eligible partition binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Transport accepts a synthetic attempt but the consumer cannot apply it. Report transport acceptance only. Retry under original delivery identity and recheck scope; do not infer business completion. For this typed boundary: Provide independently qualified `TransportReceipt` for prior `RouteEdition` A and an unavailable source for B. The reported `Outcome` for B remains unqualified; A and its evidence remain unchanged. Use a local synthetic fixture; observe no source writes.
