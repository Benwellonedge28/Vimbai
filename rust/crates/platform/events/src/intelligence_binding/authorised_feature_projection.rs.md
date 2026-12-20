<!-- Authorised Feature Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorised feature projection contract for Events `intelligence_binding`. The planned target `src/intelligence_binding/authorised_feature_projection.rs` is declared in its pinned owner design, line 2420.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Preserve authorised feature projection with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero.

# Integration

~~~text
authorized external scope or source-domain fact owners
   ↓
Authorised Feature Projection
   ↓
bounded routed evidence descriptors
~~~

# Scalability

No semantic limit is imposed on eligible authorised feature projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A ledger candidate event and a separately verified posting receipt share an operation; only the latter qualifies Posted. Cross-Book fanout requires explicit scoped audience approval. In the authorised feature projection projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
