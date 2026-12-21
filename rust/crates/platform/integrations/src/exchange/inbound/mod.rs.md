# Ownership

This file owns the exchange / inbound module surface contract for Integrations `exchange/inbound`. The planned target `src/exchange/inbound/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1208.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1208](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1208).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `acknowledgement_binding.rs`, `receive.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes original package-received observation reference and independently supplied validation/acceptance metadata. Import cannot execute or issue authority. Exact direct Rust child contracts: receive.rs, acknowledgement_binding.rs. Direct owner-local child contracts: `acknowledgement_binding.rs.md`, `receive.rs.md`.

# Integration

```text
authorized source documents and mapping edition
   ↓
exchange / inbound module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible exchange / inbound module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two dummy inbound observation records share title but distinct package IDs, one missing result pointer. Reader no import.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i02`. This is design qualification only; execution and owner acceptance remain NotRun.
