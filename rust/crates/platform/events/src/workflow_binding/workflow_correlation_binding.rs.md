<!-- Workflow Correlation Binding typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the workflow correlation binding contract for Events `workflow_binding`. The pinned owner design declares `src/workflow_binding/workflow_correlation_binding.rs` at line 2439.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Carry workflow correlation binding with the exact qualified workflow binding record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
authorized external scope or source-domain fact owners
   ↓
Workflow Correlation Binding typed evidence
   ↓
bounded routed evidence descriptors
~~~

# Scalability

No semantic limit is imposed on eligible workflow correlation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A ledger candidate event and a separately verified posting receipt share an operation; only the latter qualifies Posted. Cross-Book fanout requires explicit scoped audience approval. For this typed boundary: Provide independently qualified `SourceOwner` for prior `ExchangeEdition` A and an unavailable source for B. The reported `Outcome` for B remains unqualified; A and its evidence remain unchanged. Use a local synthetic fixture; observe no source writes.
