# Ownership

This file owns the exchange module surface contract for Integrations `exchange`. The planned target `src/exchange/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1199.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1199](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1199).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `bidirectional/`, `exchange_checkpoint.rs`, `exchange_context.rs`, `exchange_contract.rs`, `exchange_descriptor.rs`, `exchange_direction.rs`, `exchange_session.rs`, `inbound/`, `outbound/`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes original package, incoming/outgoing descriptors and supplied observation/acceptance metadata. Import cannot execute or issue authority. Exact direct Rust child contracts: exchange_descriptor.rs, exchange_context.rs, exchange_contract.rs, exchange_direction.rs, exchange_session.rs, exchange_checkpoint.rs, inbound/mod.rs, outbound/mod.rs, bidirectional/mod.rs. Direct owner-local child contracts: `bidirectional/mod.rs.md`, `exchange_checkpoint.rs.md`, `exchange_context.rs.md`, `exchange_contract.rs.md`, `exchange_descriptor.rs.md`, `exchange_direction.rs.md`, `exchange_session.rs.md`, `inbound/mod.rs.md`, `outbound/mod.rs.md`.

# Integration

```text
authorized source documents and mapping edition
   ↓
exchange module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible exchange module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I02](../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock exchange records share label but distinct scope and source IDs; one incomplete coverage. Reader no exchange.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i02`. This is design qualification only; execution and owner acceptance remain NotRun.
