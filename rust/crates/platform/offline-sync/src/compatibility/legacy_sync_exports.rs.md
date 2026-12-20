<!-- Legacy sync exports; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy sync exports contract for Offline Sync `compatibility`. The planned target `src/compatibility/legacy_sync_exports.rs` appears in the pinned master at source line 2543. The pinned owner design declares `src/compatibility/legacy_sync_exports.rs` at line 2543.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. For legacy sync exports, enforce current scope and emit versioned, redacted output. Visibility and delivery outcome must not be interpreted as an authority decision.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Legacy sync exports
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible legacy sync exports work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. Module assertion: The old peer still reproduces its available draft export fields; leave unsupported authoritative references unavailable rather than manufacturing defaults.
