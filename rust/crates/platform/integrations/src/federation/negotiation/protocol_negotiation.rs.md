# Ownership

This file owns the protocol negotiation contract for Integrations `federation/negotiation`. The planned target `src/federation/negotiation/protocol_negotiation.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1944.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1944; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. For protocol negotiation, record the federation / negotiation fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Historical negotiation descriptor distinguishes advertised options, recorded selection and conformance evidence; an option list is not a selected protocol.

# Integration

```text
approved provider binding and current Book policy
   ↓
protocol negotiation
   ↓
safe data admission and redacted telemetry
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible protocol negotiation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic transcript summary advertises P1 and P2 but contains no recorded selection; catalogue returns two options and empty selected edition.

Apply [I05](../../../INTEGRATIONS-ACCEPTANCE-169.md#i05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
