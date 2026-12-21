<!-- Ledger Feed Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the ledger feed reconciliation contract for Events `financial/ledger`. The pinned owner design declares `src/financial/ledger/ledger_feed_reconciliation.rs` at line 1789.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Qualify authorized ledger feed reconciliation at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data.

# Integration

~~~text
authorized external scope or source-domain fact owners
   ↓
Ledger Feed Reconciliation
   ↓
bounded routed evidence descriptors
~~~

# Scalability

No semantic limit is imposed on eligible ledger feed reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A ledger candidate event and a separately verified posting receipt share an operation; only the latter qualifies Posted. Cross-Book fanout requires explicit scoped audience approval. For the ledger feed reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
