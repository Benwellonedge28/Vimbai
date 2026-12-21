# Ownership

This file owns the planned agricultural trade **grading** classification binding contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L903). The Trade family owns agricultural generic produce metadata and evidence references; this file narrows that responsibility to the named agricultural trade grading observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Seasonal plan and observed acceptance separate; no actual sanitary/legal conclusion. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped agricultural trade grading observation with explicit owner source and edition. Do not infer category or legal treatment from displayed text; retain declared external classification as reference. The logical fields are owner taxonomy ref, declared edition, scoped item reference; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned agricultural trade source observation and opaque owner reference
   ↓
Trade agricultural trade/grading classification binding
   ↓
typed grading observation or explicit unresolved qualification
```

Pass the declared grading fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate agricultural trade grading observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated grading result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing grading. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ClassificationUnknown` denotes a mismatch in the named grading record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the agricultural trade grading observation discriminator, with owner taxonomy ref, declared edition, scoped item reference. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: produce P1 10 units, inspected 8, accepted 7. Within this fixture compare the agricultural trade/grading observation using its named owner taxonomy ref, declared edition, scoped item reference. Two categories same label and differing taxonomy IDs remain distinct; unknown category not auto-selected. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
