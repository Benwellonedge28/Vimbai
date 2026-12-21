# Ownership

This file owns the planned agreements **jurisdiction membership** mapping and precedence correspondence contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L998). The Trade family owns agreement identity, version, obligation and applicability records; this file narrows that responsibility to the named agreements jurisdiction membership observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Qualified external decision and proposal distinct; historical edition preserved. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped agreements jurisdiction membership observation with explicit owner source and edition. Only approved declared mapping qualifies comparison; ambiguous mapping stays unresolved, no guessed precedence. The logical fields are source and target profile references, mapping edition, candidate identities; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned agreements source observation and opaque owner reference
   ↓
Trade agreements/jurisdiction membership mapping and precedence correspondence
   ↓
typed jurisdiction membership observation or explicit unresolved qualification
```

Pass the declared jurisdiction membership fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate agreements jurisdiction membership observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated jurisdiction membership result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing jurisdiction membership. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `MappingAmbiguous` denotes a mismatch in the named jurisdiction membership record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the agreements jurisdiction membership observation discriminator, with source and target profile references, mapping edition, candidate identities. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: agreement A1 edition V1 and proposed V2 with USD20 vs USD25. Within this fixture compare the agreements/jurisdiction membership observation using its named source and target profile references, mapping edition, candidate identities. Two same-priority conflicting target references cannot resolve by input order or label; explicit ambiguity retained. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
