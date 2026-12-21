# Ownership

This file owns the planned imports / clearance **declaration** external document/evidence observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../../TRADE-DESIGN.md#L755). The Trade family owns import observation lifecycle and source document refs; this file narrows that responsibility to the named imports / clearance declaration observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Importer records, owner regulatory confirmations and receipt remain distinct; no actual customs determination. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped imports / clearance declaration observation with explicit owner source and edition. Descriptor shape does not establish authenticity, regulatory status, ownership or payment; preserve original opaque evidence. The logical fields are document or observation kind, owner-issued version ref, scoped qualification result; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned imports / clearance source observation and opaque owner reference
   ↓
Trade imports / clearance/declaration external document/evidence observation
   ↓
typed declaration observation or explicit unresolved qualification
```

Pass the declared declaration fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate imports / clearance declaration observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated declaration result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing declaration. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `DocumentEvidenceMissing` denotes a mismatch in the named declaration record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the imports / clearance declaration observation discriminator, with document or observation kind, owner-issued version ref, scoped qualification result. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: order 10 generic units, arrived 8, accepted 7. Within this fixture compare the imports / clearance/declaration observation using its named document or observation kind, owner-issued version ref, scoped qualification result. Two same-label document refs with different issued revisions stay distinct; missing owner result not qualified. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
