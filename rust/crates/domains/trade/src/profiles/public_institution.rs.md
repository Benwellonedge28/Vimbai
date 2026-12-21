# Ownership

This file owns the planned profiles **public institution** consumer profile descriptor contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L471). The Trade family owns trade profile metadata and consumer-facing defaults without hardcoded consumers; this file narrows that responsibility to the named profiles public institution observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Profile choice never changes canonical trade identity, evidence or shared financial semantics. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped profiles public institution observation with explicit owner source and edition. Profile metadata affects representation/workflow hints, never canonical amount, identity or financial authority; no fixed consumer hardcoding. The logical fields are profile identifier, edition, scoped consumer context; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned profiles source observation and opaque owner reference
   ↓
Trade profiles/public institution consumer profile descriptor
   ↓
typed public institution observation or explicit unresolved qualification
```

Pass the declared public institution fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate profiles public institution observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated public institution result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing public institution. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ProfileMismatch` denotes a mismatch in the named public institution record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the profiles public institution observation discriminator, with profile identifier, edition, scoped consumer context. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: consumer profile personal P1 and organisation P2, both referencing trade T-17. Within this fixture compare the profiles/public institution observation using its named profile identifier, edition, scoped consumer context. Two profile observations on same transaction retain same underlying original record ID and exact amount but distinct profile revisions. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
