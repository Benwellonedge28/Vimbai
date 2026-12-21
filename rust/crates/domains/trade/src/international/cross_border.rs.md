# Ownership

This file owns the planned international **cross border** typed commercial observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L639). The Trade family owns cross-border transaction metadata and jurisdiction-owner references; this file narrows that responsibility to the named international cross border observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Declared jurisdiction/profile and commercial observation distinct; no actual cross-border action. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped international cross border observation with explicit owner source and edition. Represent the named observation, not physical performance or independent financial outcome; keep owner source and kind. The logical fields are record kind, original transaction reference, exact scoped quantity or amount; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned international source observation and opaque owner reference
   ↓
Trade international/cross border typed commercial observation
   ↓
typed cross border observation or explicit unresolved qualification
```

Pass the declared cross border fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate international cross border observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated cross border result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing cross border. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ObservationKindMismatch` denotes a mismatch in the named cross border record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the international cross border observation discriminator, with record kind, original transaction reference, exact scoped quantity or amount. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: Trade IT1 with owner profiles J1 and J2 and invoice USD20. Within this fixture compare the international/cross border observation using its named record kind, original transaction reference, exact scoped quantity or amount. Two fixture observations same amount and source transaction but distinct declared record kinds are not interchangeable. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
