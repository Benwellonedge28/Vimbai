# Ownership

This file owns the planned foundation **temporal** time and cutoff representation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L396). The Trade family owns trade record identity, exact shared types, and owner provenance; this file narrows that responsibility to the named foundation temporal observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Identity, exact amount and declared unit never inferred from display label. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped foundation temporal observation with explicit owner source and edition. Retain temporal kind and declared cutoff; unknown date does not default to current time. The logical fields are effective interval descriptor, source profile, observed timestamp or period; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned foundation source observation and opaque owner reference
   ↓
Trade foundation/temporal time and cutoff representation
   ↓
typed temporal observation or explicit unresolved qualification
```

Pass the declared temporal fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate foundation temporal observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated temporal result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing temporal. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `TemporalContextMissing` denotes a mismatch in the named temporal record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the foundation temporal observation discriminator, with effective interval descriptor, source profile, observed timestamp or period. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: synthetic trade T-17 scoped to Book A; source T-17 also exists in Book B. Within this fixture compare the foundation/temporal observation using its named effective interval descriptor, source profile, observed timestamp or period. Observation before cutoff A and later observation B remain distinct; relative-dated record without supplied time context remains unresolved. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
