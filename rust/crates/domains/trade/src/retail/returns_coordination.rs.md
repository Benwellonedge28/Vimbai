# Ownership

This file owns the planned retail **returns coordination** owner performance observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L665). The Trade family owns retail exchange and return observations; this file narrows that responsibility to the named retail returns coordination observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Accepted return distinct from unqualified request and payment. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped retail returns coordination observation with explicit owner source and edition. Known promise, observed performance and qualified acceptance distinct; no real execution. The logical fields are promised scope, observed outcome ref, accepted quantity/status; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned retail source observation and opaque owner reference
   ↓
Trade retail/returns coordination owner performance observation
   ↓
typed returns coordination observation or explicit unresolved qualification
```

Pass the declared returns coordination fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate retail returns coordination observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated returns coordination result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing returns coordination. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `PerformanceIncomplete` denotes a mismatch in the named returns coordination record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the retail returns coordination observation discriminator, with promised scope, observed outcome ref, accepted quantity/status. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: 5 items observed sold, 2 accepted return and 1 return requested. Within this fixture compare the retail/returns coordination observation using its named promised scope, observed outcome ref, accepted quantity/status. Fixture commitment 10 and observed accepted 7 leaves 3 outstanding; no full settlement or discharge inferred. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
