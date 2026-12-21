# Ownership

This file owns the planned policies / commercial **transaction limits** external decision observation contract. Exact source target: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../../TRADE-DESIGN.md#L437). The Trade family owns inert externally supplied policy descriptor, version and observed applicability evidence; this file narrows that responsibility to the named policies / commercial transaction limits observation, not the whole family. It specifies a documentary interface, not current executable behavior.

# Does not own

This file does not own other Trade families' independent records, external authority decisions, payments, logistics execution, owner-domain calculations, live integrations or canonical Ledger effects. Descriptor and owner-qualified decision are distinct; no actual policy or authorization execution. Preserve external owner reference semantics; do not implement the external service here.

# Invariants

Input is a scoped policies / commercial transaction limits observation with explicit owner source and edition. Opaque externally supplied evidence only; a descriptive label does not grant authority, qualify clearance or change permission. The logical fields are owner decision reference, declared scope, record revision; the named observation kind and its source reference remain independent of any externally confirmed result. Do not fabricate a completed outcome from a shape-valid record.

# Integration

```text
versioned policies / commercial source observation and opaque owner reference
   ↓
Trade policies / commercial/transaction limits external decision observation
   ↓
typed transaction limits observation or explicit unresolved qualification
```

Pass the declared transaction limits fields and original scope to the relevant Trade aggregate. Owner-domain effects require separate externally qualified evidence; this file establishes neither a new transport endpoint nor a new dependency.

# Scalability

No semantic limit is imposed on legitimate policies / commercial transaction limits observation records. Use caller-configured work budgets and stable original identities for scoped continuation. Preserve explicit incompleteness; a sampled or budget-truncated transaction limits result cannot qualify the whole requested record set.

# Determinism

Pin the source record, Trade scope, owner profile edition, declared date or cutoff where applicable, and exact input representation before comparing transaction limits. The same source and profile produce stable observed identity and qualification status. Preserve meaningful sequence; compare unordered collections by stable scoped identity. Unknown evidence is not resolved by arrival order.

# Resource safety

Implementation requires safe Rust. Validate representation shape, bounded input work and declared profile before producing temporary observations. Use isolated synthetic fixtures; release temporary state on cancellation and retain previously qualified immutable evidence. Do not perform external actions, disclose personal data, or supply operative credentials.

# Errors

The proposed descriptive classification `DecisionEvidenceUnqualified` denotes a mismatch in the named transaction limits record; reconcile its public mapping with the family error contract before implementation. Distinguish missing scoped source, malformed input, incompatible profile, incomplete owner evidence and work-budget exhaustion. Preserve original ID and explicit unresolved status; no retry under a new operation identity.

# Serialization

Version schema/profile and the policies / commercial transaction limits observation discriminator, with owner decision reference, declared scope, record revision. These are logical data obligations rather than unilateral public field names. Preserve exact amount/unit/currency and explicit presence where applicable; absent, invalid, explicit null and exact zero differ. Retain the source owner reference, evidence qualification status and source revision independently.

# Testing

**Proposed; NotRun.** Family fixture: policy edition P1 and proposed later P2 for same trade record. Within this fixture compare the policies / commercial/transaction limits observation using its named owner decision reference, declared scope, record revision. Decision ref bound to edition A does not qualify proposed B, missing owner result remains unresolved. Compare original scope, edition and expected record kind as independent output assertions; missing owner result stays unresolved. Repeat the same fixture for determinism; no actual transaction or runtime acceptance is claimed.
