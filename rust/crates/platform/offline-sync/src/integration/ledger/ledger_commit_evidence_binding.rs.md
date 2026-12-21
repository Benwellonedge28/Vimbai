<!-- Offline-Sync ledger commit evidence binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the ledger commit evidence binding contract for Offline Sync `integration/ledger`. The planned target `src/integration/ledger/ledger_commit_evidence_binding.rs` appears in the pinned master at source line 2088.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. For ledger commit evidence binding, bind the integration / ledger record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Offline-Sync ledger commit evidence binding
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible ledger commit evidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. Separately verify this ledger commit evidence binding read model reports unavailable rather than making an unqualified owner result appear complete.
