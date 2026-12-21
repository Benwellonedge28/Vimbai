# Ownership

This file owns the intelligence binding module surface contract for Events `intelligence_binding`. The planned target `src/intelligence_binding/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2414.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2414; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Expose only declared child interfaces: `anomaly_signal_binding.rs`, `authorised_feature_projection.rs`, `intelligence_event_evidence.rs`, `intelligence_event_subscription.rs`, `intelligence_feedback_event.rs`, `pattern_event_binding.rs`, `recommendation_event_binding.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Event intelligence facade preserves advisory prediction and observation source editions separately from independently established business findings or effects. Direct child contracts: `anomaly_signal_binding.rs`, `authorised_feature_projection.rs`, `intelligence_event_evidence.rs`, `intelligence_event_subscription.rs`, `intelligence_feedback_event.rs`, `pattern_event_binding.rs`, `recommendation_event_binding.rs`.

# Integration

```text
authorized external scope or source-domain fact owners
   ↓
intelligence binding module surface
   ↓
bounded routed evidence descriptors
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible intelligence binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock source signal S predicts inventory shortage, verified count absent. Display S advisory, actual shortage unresolved, no posted stock or action.

Apply [G](../../EVENTS-ACCEPTANCE-156.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
