# Ownership

This file owns the planned corridors **transit points** geographical and declared jurisdiction references contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L618). The Trade family owns inert commercial corridor descriptor and geographic source references; this file narrows that responsibility to the named corridors transit points observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Different corridor identities and observations retained; no real routing or clearance. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped corridors transit points observation with explicit owner source and edition. Place labels and commercial context alone do not determine legal, tax or transport status. The logical fields are place ref, source authority/profile, observation revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned corridors source observation and opaque owner reference
   ↓
Trade corridors/transit points geographical and declared jurisdiction references
   ↓
typed transit points observation or explicit unresolved qualification
```

Pass the declared transit points fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate corridors transit points observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated transit points result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing transit points. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `PlaceContextMissing` denotes a mismatch in the named transit points record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the corridors transit points observation discriminator, with place ref, source authority/profile, observation revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: Corridor C1 references origin O1 destination D1; C2 differs. Within this fixture compare the corridors/transit points observation using its named place ref, source authority/profile, observation revision. Same place name with different profile IDs remains distinct; missing declared context not inferred. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
