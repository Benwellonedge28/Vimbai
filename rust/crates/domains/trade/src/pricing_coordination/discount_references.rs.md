# Ownership

This file owns the planned pricing coordination **discount references** exact monetary amount and basis contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L1042). The Trade family owns owner-approved price basis and historical revision; this file narrows that responsibility to the named pricing coordination discount references observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Price edition and exact unit retained; no independent pricing policy. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped pricing coordination discount references observation with explicit owner source and edition. Use shared Money semantics, no implicit FX rate or independent financial calculation; provisional and qualified amounts distinct. The logical fields are exact amount and currency, basis reference, owner edition; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned pricing coordination source observation and opaque owner reference
   ↓
Trade pricing coordination/discount references exact monetary amount and basis
   ↓
typed discount references observation or explicit unresolved qualification
```

Pass the declared discount references fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate pricing coordination discount references observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated discount references result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing discount references. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `AmountBasisMismatch` denotes a mismatch in the named discount references record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the pricing coordination discount references observation discriminator, with exact amount and currency, basis reference, owner edition. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: quote P1 USD2 per item, later P2 USD3; 7 units observed. Within this fixture compare the pricing coordination/discount references observation using its named exact amount and currency, basis reference, owner edition. Owner-observed USD20 and another USD20 in different basis/revision remain separate; absent amount differs from exact USD0. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
