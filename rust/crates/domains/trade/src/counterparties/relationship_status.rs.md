# Ownership

This file owns the planned counterparties **relationship status** participant and relationship observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L588). The Trade family owns opaque counterparty record associations and external evidence; this file narrows that responsibility to the named counterparties relationship status observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Same name or owner-supplied status label does not prove counterparty eligibility. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped counterparties relationship status observation with explicit owner source and edition. Separate actor identity, commercial role and external evidence; do not infer privileges from relationship. The logical fields are participant ref, role discriminator, relationship revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned counterparties source observation and opaque owner reference
   ↓
Trade counterparties/relationship status participant and relationship observation
   ↓
typed relationship status observation or explicit unresolved qualification
```

Pass the declared relationship status fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate counterparties relationship status observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated relationship status result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing relationship status. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `RoleMismatch` denotes a mismatch in the named relationship status record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the counterparties relationship status observation discriminator, with participant ref, role discriminator, relationship revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: status observation for counterparty C1 and differing source edition C2. Within this fixture compare the counterparties/relationship status observation using its named participant ref, role discriminator, relationship revision. Two role observations sharing party ID but different role kind retain distinct scoped records. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
