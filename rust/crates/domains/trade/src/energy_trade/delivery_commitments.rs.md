# Ownership

This file owns the planned energy trade **delivery commitments** commitment and obligation observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L929). The Trade family owns generic energy trade quantity and owner meter references; this file narrows that responsibility to the named energy trade delivery commitments observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Actual observation and estimate distinct, no energy provisioning. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped energy trade delivery commitments observation with explicit owner source and edition. Promise/reported progress not owner-qualified performance or payment; retain source links. The logical fields are original obligation ref, promised quantity or amount, accepted/observed status; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned energy trade source observation and opaque owner reference
   ↓
Trade energy trade/delivery commitments commitment and obligation observation
   ↓
typed delivery commitments observation or explicit unresolved qualification
```

Pass the declared delivery commitments fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate energy trade delivery commitments observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated delivery commitments result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing delivery commitments. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ObligationOutstanding` denotes a mismatch in the named delivery commitments record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the energy trade delivery commitments observation discriminator, with original obligation ref, promised quantity or amount, accepted/observed status. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: meter observation E1 10 kWh and estimate E2 12 kWh. Within this fixture compare the energy trade/delivery commitments observation using its named original obligation ref, promised quantity or amount, accepted/observed status. Promised 10 abstract units, 7 accepted under fixture, remainder 3; no full discharge without owner result. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
