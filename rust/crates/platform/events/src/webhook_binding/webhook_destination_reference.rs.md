<!-- Webhook binding / webhook destination reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the webhook destination reference contract for Events `webhook_binding`. The planned target `src/webhook_binding/webhook_destination_reference.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1558.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Validate webhook destination reference against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
authorized dispatch intent and configured provider bindings
   ↓
Webhook binding / webhook destination reference
   ↓
transport attempt and independent consumer receipt review
~~~

# Scalability

No semantic limit is imposed on eligible webhook destination reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/webhook_binding/webhook_destination_reference.rs, use an isolated fixture for this contract: Validate webhook destination reference against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
