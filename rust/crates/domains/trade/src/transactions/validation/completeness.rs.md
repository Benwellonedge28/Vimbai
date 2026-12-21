# Ownership

This file owns the planned transactions / validation **completeness** independent qualification contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../../TRADE-DESIGN.md#L529). The Trade family owns commercial aggregate and independently qualified owner record references; this file narrows that responsibility to the named transactions / validation completeness observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Draft, commercial commitment, receipt, acceptance, invoice and financial posting remain separate. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped transactions / validation completeness observation with explicit owner source and edition. Validate only defined record and evidence scope; structural validity not independent owner decision or legal applicability. The logical fields are requirement reference, scope revision, compared record-set references; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned transactions / validation source observation and opaque owner reference
   ↓
Trade transactions / validation/completeness independent qualification
   ↓
typed completeness observation or explicit unresolved qualification
```

Pass the declared completeness fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate transactions / validation completeness observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated completeness result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing completeness. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `EvidenceIncomplete` denotes a mismatch in the named completeness record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the transactions / validation completeness observation discriminator, with requirement reference, scope revision, compared record-set references. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: trade T1 ordered 10 generic units at USD2; observed acceptance 7, invoice reference I1. Within this fixture compare the transactions / validation/completeness observation using its named requirement reference, scope revision, compared record-set references. Expected distinct refs A/B/C with only A/B present; incomplete result, not complete even if summary amount agrees. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
