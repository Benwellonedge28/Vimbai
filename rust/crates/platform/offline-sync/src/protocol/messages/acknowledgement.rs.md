<!-- Acknowledgement; planned design only, no implementation claimed. -->

# Ownership

This file owns the acknowledgement contract for Offline Sync `protocol/messages`. The planned target `src/protocol/messages/acknowledgement.rs` appears in the pinned master at source line 607. The pinned owner design declares `src/protocol/messages/acknowledgement.rs` at line 607.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. For acknowledgement, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Acknowledgement
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible acknowledgement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. Module assertion: An ordinary acknowledged message from an older peer advances only supported transport state; fields absent from that edition prove neither application nor posting.
