<!-- Federation / schema negotiation; planned design only, no implementation claimed. -->

# Ownership

This file owns the schema negotiation contract for Integrations `federation/negotiation`. The planned target `src/federation/negotiation/schema_negotiation.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1945.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. For schema negotiation, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved provider binding and current Book policy
   ↓
Federation / schema negotiation
   ↓
safe data admission and redacted telemetry
~~~

# Scalability

No semantic limit is imposed on eligible schema negotiation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/negotiation/schema_negotiation.rs, use an isolated fixture for this contract: For schema negotiation, preserve raw reference, source unit, schema edition and row outcome. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
