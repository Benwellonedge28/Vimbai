<!-- Database offline recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/offline_binding/offline_recovery.rs` responsibility from the Database design. Preserve original local operation IDs and quarantine unresolved or unauthorized effects; no resurrected grants or auto-replay with changed content. No implementation file exists at this planned path at the baseline.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Preserve original local operation IDs and quarantine unresolved or unauthorized effects; no resurrected grants or auto-replay with changed content. Bind authorized scope and the applicable `DeviceId, SourceCut, OriginalEffectId, LeaseRevision, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Accepted offline operation, replica update or lease reference
   ↓
Database offline recovery
   ↓
Current-authority qualified effect or quarantined item
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `StaleAuthority, IncompatibleReplay or UnresolvedSubmit` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `DeviceId, SourceCut, OriginalEffectId, LeaseRevision, Outcome` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** **Offline / NotRun.** A device submits an approved-at-capture operation after access revocation. Keep local provisional audit evidence, refuse new protected commit and do not grant writes when restoring its old backup. Separately verify this offline recovery read model reports unavailable rather than making an unqualified owner result appear complete.
