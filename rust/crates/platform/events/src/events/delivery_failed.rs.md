# Ownership

This file owns the delivery failed contract for Events `events`. The planned target `src/events/delivery_failed.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2473.

Exact repository placement verified against [pinned master](../../PLATFORM-EVENTS-DESIGN.md) line 2473 for `rust/crates/platform/events/src/events/delivery_failed.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Keep delivery failed pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

Reconciliation rule: This future catalogue leaf represents a recorded failure outcome tied to an attempt, not source mutation or retry decision. The active flat src/events.rs remains authoritative until separate migration; only inert record metadata is specified.

# Integration

```text
authorized external scope or source-domain fact owners
   ↓
delivery failed
   ↓
bounded routed evidence descriptors
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible delivery failed work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): D2 contains a failed attempt A1 and earlier accepted source receipt R1; retain A1 failure and R1 unchanged.

Case trace: [g](../../EVENTS-ACCEPTANCE-156.md#g).

Apply [G](../../EVENTS-ACCEPTANCE-156.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
