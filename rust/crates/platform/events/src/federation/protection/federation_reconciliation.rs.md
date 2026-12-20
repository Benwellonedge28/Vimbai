<!-- Federation / federation reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the federation reconciliation contract for Events `federation/protection`. The planned target `src/federation/protection/federation_reconciliation.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 2090.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Qualify authorized federation reconciliation at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
authorized external scope or source-domain fact owners
   ↓
Federation / federation reconciliation
   ↓
bounded routed evidence descriptors
~~~

# Scalability

No semantic limit is imposed on eligible federation reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/protection/federation_reconciliation.rs, use an isolated fixture for this contract: Qualify authorized federation reconciliation at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
