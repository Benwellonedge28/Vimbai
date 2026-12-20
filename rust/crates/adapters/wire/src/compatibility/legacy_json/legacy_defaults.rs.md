<!-- Adapters/Wire legacy defaults contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy defaults contract for Wire `compatibility/legacy_json`. The planned target `src/compatibility/legacy_json/legacy_defaults.rs` appears in the pinned master at source line 1618.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. For legacy defaults, bind the compatibility / legacy json record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
approved contract and immutable source data
   ↓
Adapters/Wire legacy defaults contract
   ↓
Wire envelope and owning API adapter
~~~

# Scalability

No semantic limit is imposed on eligible legacy defaults work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An unsupported required schema returns its typed incompatibility without a side effect or a misleading successful response. Verify the legacy defaults result tracks its own scoped evidence; an unavailable owner result stays unresolved.
