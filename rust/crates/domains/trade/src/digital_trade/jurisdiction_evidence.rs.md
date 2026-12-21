# Ownership

This file owns the planned digital trade **jurisdiction evidence** evidence record qualification contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L871). The Trade family owns digital trade descriptor and delivery/license owner evidence; this file narrows that responsibility to the named digital trade jurisdiction evidence observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Inert license ref and owner acceptance remain distinct; no actual license activation. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped digital trade jurisdiction evidence observation with explicit owner source and edition. Metadata, provenance and independent owner qualification differ; absence of owner result stays unverified. The logical fields are source evidence reference, declared scope, version, observed qualification state; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned digital trade source observation and opaque owner reference
   ↓
Trade digital trade/jurisdiction evidence evidence record qualification
   ↓
typed jurisdiction evidence observation or explicit unresolved qualification
```

Pass the declared jurisdiction evidence fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate digital trade jurisdiction evidence observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated jurisdiction evidence result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing jurisdiction evidence. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `EvidenceUnqualified` denotes a mismatch in the named jurisdiction evidence record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the digital trade jurisdiction evidence observation discriminator, with source evidence reference, declared scope, version, observed qualification state. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: digital item D1, requested delivery count 4 and qualified observed 3. Within this fixture compare the digital trade/jurisdiction evidence observation using its named source evidence reference, declared scope, version, observed qualification state. Two source refs expected, only one received with same summary label; incomplete evidence rather than verified. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
