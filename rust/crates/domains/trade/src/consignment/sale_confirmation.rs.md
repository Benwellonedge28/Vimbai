# Ownership

This file owns the planned consignment **sale confirmation** versioned record lifecycle contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L700). The Trade family owns consigned quantity, custody/ownership observations and sale evidence; this file narrows that responsibility to the named consignment sale confirmation observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Ownership, custody and sale acceptance independently observed. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped consignment sale confirmation observation with explicit owner source and edition. Record proposal and independent owner outcome distinct; no action performed or authority established. The logical fields are observation kind, original record ref, observed owner result revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned consignment source observation and opaque owner reference
   ↓
Trade consignment/sale confirmation versioned record lifecycle
   ↓
typed sale confirmation observation or explicit unresolved qualification
```

Pass the declared sale confirmation fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate consignment sale confirmation observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated sale confirmation result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing sale confirmation. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `OutcomeUnknown` denotes a mismatch in the named sale confirmation record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the consignment sale confirmation observation discriminator, with observation kind, original record ref, observed owner result revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: 10 consigned, 6 observed sold, 3 returned, 1 unresolved. Within this fixture compare the consignment/sale confirmation observation using its named observation kind, original record ref, observed owner result revision. Proposed status change record with original ID and absent owner result stays pending; prior qualified state remains historical. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
