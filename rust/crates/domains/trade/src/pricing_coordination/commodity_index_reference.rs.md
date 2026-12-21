# Ownership

This file owns the planned pricing coordination **commodity index reference** opaque reference binding contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L1043). The Trade family owns owner-approved price basis and historical revision; this file narrows that responsibility to the named pricing coordination commodity index reference observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Price edition and exact unit retained; no independent pricing policy. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped pricing coordination commodity index reference observation with explicit owner source and edition. Resolve only matching record kind and scope; no guessed external result or implicit permissions. The logical fields are original owner kind, scoped identity, owner revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned pricing coordination source observation and opaque owner reference
   ↓
Trade pricing coordination/commodity index reference opaque reference binding
   ↓
typed commodity index reference observation or explicit unresolved qualification
```

Pass the declared commodity index reference fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate pricing coordination commodity index reference observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated commodity index reference result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing commodity index reference. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `ReferenceScopeMismatch` denotes a mismatch in the named commodity index reference record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the pricing coordination commodity index reference observation discriminator, with original owner kind, scoped identity, owner revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: quote P1 USD2 per item, later P2 USD3; 7 units observed. Within this fixture compare the pricing coordination/commodity index reference observation using its named original owner kind, scoped identity, owner revision. Two reference observations with same local text but different owner type or scope cannot satisfy the same required reference. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
