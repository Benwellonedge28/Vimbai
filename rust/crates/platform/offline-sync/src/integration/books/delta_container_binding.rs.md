<!-- Offline-Sync delta container binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the delta container binding contract for Offline Sync `integration/books`. The planned target `src/integration/books/delta_container_binding.rs` appears in the pinned master at source line 2207.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. For delta container binding, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Offline-Sync delta container binding
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible delta container binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. Separately verify this delta container binding read model reports unavailable rather than making an unqualified owner result appear complete.
