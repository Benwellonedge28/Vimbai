# Ownership

This file owns the planned policies / operational **offline** inert externally supplied policy category contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../../TRADE-DESIGN.md#L450). The Trade family owns inert externally supplied policy descriptor, version and observed applicability evidence; this file narrows that responsibility to the named policies / operational offline observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Descriptor and owner-qualified decision are distinct; no actual policy or authorization execution. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped policies / operational offline observation with explicit owner source and edition. Policy descriptor carries source context and observed owner qualification only; no policy execution or legal determination. The logical fields are policy category, owner edition, applicable context reference; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned policies / operational source observation and opaque owner reference
   ↓
Trade policies / operational/offline inert externally supplied policy category
   ↓
typed offline observation or explicit unresolved qualification
```

Pass the declared offline fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate policies / operational offline observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated offline result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing offline. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `PolicyContextMissing` denotes a mismatch in the named offline record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the policies / operational offline observation discriminator, with policy category, owner edition, applicable context reference. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: policy edition P1 and proposed later P2 for same trade record. Within this fixture compare the policies / operational/offline observation using its named policy category, owner edition, applicable context reference. Same policy family different declared category must preserve distinct records; absent owner outcome stays unresolved. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
