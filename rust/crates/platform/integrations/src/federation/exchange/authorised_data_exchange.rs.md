# Ownership

This file owns the authorised data exchange contract for Integrations `federation/exchange`. The planned target `src/federation/exchange/authorised_data_exchange.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1950.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1950](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1950).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. For authorised data exchange, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

**File-specific invariant:** Owner-local read/record boundary preserves opaque supplied exchange-review request descriptor and exact scope/package edition; no authority decision or data transfer. Keep original source identities, edition and supplied independent coverage separate from authority, execution or external outcome. No communication or protected data follows a catalogue read.

# Integration

```text
approved provider binding and current Book policy
   ↓
authorised data exchange
   ↓
safe data admission and redacted telemetry
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible authorised data exchange work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I05](../../../INTEGRATIONS-ACCEPTANCE-169.md#i05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock exchange requests share title but differ Book scopes and source editions. One has missing supplied review pointer. Catalogue returns metadata only, no exchange.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i05`. This is design qualification only; execution and owner acceptance remain NotRun.
