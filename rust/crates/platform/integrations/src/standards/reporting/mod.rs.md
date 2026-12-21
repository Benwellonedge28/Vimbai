# Ownership

This file owns the standards / reporting module surface contract for Integrations `standards/reporting`. The planned target `src/standards/reporting/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 918.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:918](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L918).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `inline_xbrl/`, `regulatory_exchange/`, `saft/`, `sdmx/`, `xbrl/`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** The reporting representation catalogue facade exposes exactly xbrl/mod.rs, inline_xbrl/mod.rs, saft/mod.rs, sdmx/mod.rs and regulatory_exchange/mod.rs, necessary proposed directory entries at master lines 919–923. Distinguish report representation, presentation linkage, audit-file scope, dataset structure and regulatory receipt metadata without substituting reporting calculations, legal meaning or actual conformance. Direct owner-local child contracts: `inline_xbrl/mod.rs.md`, `regulatory_exchange/mod.rs.md`, `saft/mod.rs.md`, `sdmx/mod.rs.md`, `xbrl/mod.rs.md`.

# Integration

```text
authorized source documents and mapping edition
   ↓
standards / reporting module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible standards / reporting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Synthetic R1 XBRL descriptor has taxonomy review reference; R2 inline-XBRL has presentation but no linked structure; R3 SAF-T has period label only; R4 SDMX unknown structure edition; R5 regulatory receipt label lacks owner result. Preserve five family kinds and distinct unresolved evidence, no published, filed or approved report inferred.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i02`. This is design qualification only; execution and owner acceptance remain NotRun.
