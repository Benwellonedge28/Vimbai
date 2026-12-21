<!-- Federation / receipt binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the receipt binding contract for Integrations `federation/exchange`. The planned target `src/federation/exchange/receipt_binding.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1952.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. For receipt binding, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved provider binding and current Book policy
   ↓
Federation / receipt binding
   ↓
safe data admission and redacted telemetry
~~~

# Scalability

No semantic limit is imposed on eligible receipt binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/exchange/receipt_binding.rs, use an isolated fixture for this contract: For receipt binding, record transport, receiver processing and owner effect separately, using the same scoped original operation. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
