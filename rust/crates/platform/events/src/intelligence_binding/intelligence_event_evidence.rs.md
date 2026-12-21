<!-- Intelligence binding / intelligence event evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the intelligence event evidence contract for Events `intelligence_binding`. The planned target `src/intelligence_binding/intelligence_event_evidence.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2421.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Validate intelligence event evidence against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
authorized external scope or source-domain fact owners
   ↓
Intelligence binding / intelligence event evidence
   ↓
bounded routed evidence descriptors
~~~

# Scalability

No semantic limit is imposed on eligible intelligence event evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/intelligence_binding/intelligence_event_evidence.rs, use an isolated fixture for this contract: Validate intelligence event evidence against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
