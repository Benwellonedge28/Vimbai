# Ownership

This file owns the planned commercial terms / incoterms **registry** identity and registry contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../../TRADE-DESIGN.md#L955). The Trade family owns owner-supplied commercial term edition, place and duty/cost references; this file narrows that responsibility to the named commercial terms / incoterms registry observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. No independent interpretation of law, incoterms or obligations; owner-supplied references only. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped commercial terms / incoterms registry observation with explicit owner source and edition. Use exact identity and revision; registry lookup returns observed named record or unresolved, never equivalence by label. The logical fields are opaque scoped record identifier, source namespace, revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned commercial terms / incoterms source observation and opaque owner reference
   ↓
Trade commercial terms / incoterms/registry identity and registry
   ↓
typed registry observation or explicit unresolved qualification
```

Pass the declared registry fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate commercial terms / incoterms registry observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated registry result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing registry. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `IdentityScopeMismatch` denotes a mismatch in the named registry record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the commercial terms / incoterms registry observation discriminator, with opaque scoped record identifier, source namespace, revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: terms edition T1 and T2 refer different named place P1/P2. Within this fixture compare the commercial terms / incoterms/registry observation using its named opaque scoped record identifier, source namespace, revision. Same local ID under fixture scopes A and B gives distinct records; repeated A observation retains original reference. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
