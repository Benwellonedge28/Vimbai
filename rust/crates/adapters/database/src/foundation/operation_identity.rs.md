<!-- Adapters/Database operation identity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/foundation/operation_identity.rs` responsibility from the Database design. Bind scope, intended effect and canonical input identity; equivalent replay recovers original outcome and changed payload conflicts. No implementation file exists at this planned path at the baseline.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Bind scope, intended effect and canonical input identity; equivalent replay recovers original outcome and changed payload conflicts. Bind authorized scope and the applicable `StoreId, ScopeKey, StableId, Revision, RecordedCut` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Approved adapter request and immutable reference
   ↓
Adapters/Database operation identity contract
   ↓
Scope/revision-qualified object or stable lookup
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `RevisionConflict, NonComparableSequence or InvalidIdentity` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `StoreId, ScopeKey, StableId, Revision, RecordedCut` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** **Base / NotRun.** Two Books use the same local record ID and a tied timestamp. Scoped IDs still differ and the stable order produces no omission or duplicate after resume. Verify the operation identity result tracks its own scoped evidence; an unavailable owner result stays unresolved.
