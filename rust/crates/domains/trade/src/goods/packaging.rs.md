# Ownership

This file owns the planned goods **packaging** typed commercial observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L834). The Trade family owns trade line, exact unit, catalogue and origin metadata; this file narrows that responsibility to the named goods packaging observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Quantity units and product identities retain distinct meaning. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped goods packaging observation with explicit owner source and edition. Represent the named observation, not physical performance or independent financial outcome; keep owner source and kind. The logical fields are record kind, original transaction reference, exact scoped quantity or amount; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned goods source observation and opaque owner reference
   ↓
Trade goods/packaging typed commercial observation
   ↓
typed packaging observation or explicit unresolved qualification
```

Pass the declared packaging fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate goods packaging observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated packaging result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing packaging. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ObservationKindMismatch` denotes a mismatch in the named packaging record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the goods packaging observation discriminator, with record kind, original transaction reference, exact scoped quantity or amount. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: line G1 10 kg, line G2 10 each; same descriptive name. Within this fixture compare the goods/packaging observation using its named record kind, original transaction reference, exact scoped quantity or amount. Two fixture observations same amount and source transaction but distinct declared record kinds are not interchangeable. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
