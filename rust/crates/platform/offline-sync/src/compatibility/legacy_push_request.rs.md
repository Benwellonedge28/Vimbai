<!-- Legacy push request; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy push request contract for Offline Sync `compatibility`. The planned target `src/compatibility/legacy_push_request.rs` appears in the pinned master at source line 2545. The pinned owner design declares `src/compatibility/legacy_push_request.rs` at line 2545.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. For legacy push request, bind the compatibility record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Legacy push request
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible legacy push request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. Module assertion: An older peer's request may create a scoped provisional submission record; it cannot implicitly ask for protected posting using absent capability fields.
