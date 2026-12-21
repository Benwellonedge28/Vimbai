# Ownership

This file owns the planned commodities **quantity commitments** quantity and set reconciliation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L883). The Trade family owns commodity record, exact quantity/grade and source-price observations; this file narrows that responsibility to the named commodities quantity commitments observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Grade, unit and independent acceptance retained. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped commodities quantity commitments observation with explicit owner source and edition. Magnitude cannot substitute unit or source identity; requested and accepted quantities separate. The logical fields are exact quantity and unit, original line reference, observed accepted quantity; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned commodities source observation and opaque owner reference
   ↓
Trade commodities/quantity commitments quantity and set reconciliation
   ↓
typed quantity commitments observation or explicit unresolved qualification
```

Pass the declared quantity commitments fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate commodities quantity commitments observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated quantity commitments result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing quantity commitments. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `QuantityMismatch` denotes a mismatch in the named quantity commitments record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the commodities quantity commitments observation discriminator, with exact quantity and unit, original line reference, observed accepted quantity. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: generic commodity Q1 planned 10 kg, accepted 7 kg grade G1. Within this fixture compare the commodities/quantity commitments observation using its named exact quantity and unit, original line reference, observed accepted quantity. Fixture expected 10 units and observed 7 accepted in same unit; discrepancy 3. If a reference or unit differs result remains incomplete. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
