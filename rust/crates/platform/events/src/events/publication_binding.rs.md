# Ownership

This file owns the publication binding contract for Events `events`. The planned target `src/events/publication_binding.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2483.

Exact repository placement verified against [pinned master](../../PLATFORM-EVENTS-DESIGN.md) line 2483 for `rust/crates/platform/events/src/events/publication_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Qualify publication binding against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

Reconciliation rule: The catalogue binding descriptor links an already-qualified source event reference and audience-evidence reference to a publication observation; no publication, grant or transport action follows from reading metadata. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
authorized external scope or source-domain fact owners
   ↓
publication binding
   ↓
bounded routed evidence descriptors
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible publication binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Publication evidence P2 names event E1 and audience record edition 1; proposed descriptor cites edition 2. Report mismatch and no confirmed result, with no dispatch.

Case trace: [g](../../EVENTS-ACCEPTANCE-156.md#g).

Apply [G](../../EVENTS-ACCEPTANCE-156.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
