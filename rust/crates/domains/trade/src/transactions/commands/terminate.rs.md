# Ownership

This file owns the planned transactions / commands **terminate** versioned record lifecycle contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../../TRADE-DESIGN.md#L526). The Trade family owns commercial aggregate and independently qualified owner record references; this file narrows that responsibility to the named transactions / commands terminate observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Draft, commercial commitment, receipt, acceptance, invoice and financial posting remain separate. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped transactions / commands terminate observation with explicit owner source and edition. Record proposal and independent owner outcome distinct; no action performed or authority established. The logical fields are observation kind, original record ref, observed owner result revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned transactions / commands source observation and opaque owner reference
   ↓
Trade transactions / commands/terminate versioned record lifecycle
   ↓
typed terminate observation or explicit unresolved qualification
```

Pass the declared terminate fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate transactions / commands terminate observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated terminate result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing terminate. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `OutcomeUnknown` denotes a mismatch in the named terminate record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the transactions / commands terminate observation discriminator, with observation kind, original record ref, observed owner result revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: trade T1 ordered 10 generic units at USD2; observed acceptance 7, invoice reference I1. Within this fixture compare the transactions / commands/terminate observation using its named observation kind, original record ref, observed owner result revision. Proposed status change record with original ID and absent owner result stays pending; prior qualified state remains historical. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
