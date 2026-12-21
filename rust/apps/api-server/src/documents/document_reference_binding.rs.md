<!-- Document Reference Binding scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the document reference binding contract for Api Server `documents`. The pinned owner design declares `src/documents/document_reference_binding.rs` at line 2415.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. For document reference binding, pin permitted projection, revision and cursor or range. Transport and materialization statuses are not proof of receiver effect.

# Integration

~~~text
authorized peer, document and delivery projection
   ↓
Document Reference Binding scoped contract
   ↓
staged exchange and independently qualified application
~~~

# Scalability

No semantic limit is imposed on eligible document reference binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two of three artifact chunks arrive, then recipient access is revoked. Retain staged progress but no new protected disclosure or completed business state. File-specific observation to verify: For document reference binding, pin permitted projection, revision and cursor or range. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
