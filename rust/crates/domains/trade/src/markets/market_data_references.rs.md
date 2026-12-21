# Ownership

This file owns the planned markets **market data references** opaque reference binding contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L610). The Trade family owns market profile reference, observation and revision; this file narrows that responsibility to the named markets market data references observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Market record observation and qualified source applicability remain separate. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped markets market data references observation with explicit owner source and edition. Resolve only matching record kind and scope; no guessed external result or implicit permissions. The logical fields are original owner kind, scoped identity, owner revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned markets source observation and opaque owner reference
   ↓
Trade markets/market data references opaque reference binding
   ↓
typed market data references observation or explicit unresolved qualification
```

Pass the declared market data references fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate markets market data references observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated market data references result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing market data references. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ReferenceScopeMismatch` denotes a mismatch in the named market data references record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the markets market data references observation discriminator, with original owner kind, scoped identity, owner revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: Market M1 and M2 share display label but different scoped source IDs. Within this fixture compare the markets/market data references observation using its named original owner kind, scoped identity, owner revision. Two reference observations with same local text but different owner type or scope cannot satisfy the same required reference. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
