## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What the crate shares: its errors and `Figure`.

<!-- Src Foundation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capabilities.rs`, `context.rs`, `errors.rs`, `invariants.rs`, `limits.rs`, `metadata.rs`, `policies.rs`, `provenance.rs`, `resolution.rs`, `result.rs`, `traits.rs`, `types.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 492.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Publish explicit presentation contracts and typed status, pinned locale and dataset capabilities; integration never changes authoritative quantities or identity. Export the declared local interfaces: `capabilities.rs`, `context.rs`, `contracts/`, `errors.rs`, `invariants.rs`, `limits.rs`, `metadata.rs`, `policies.rs`, `provenance.rs`, `resolution.rs`, `result.rs`, `traits.rs`, `types.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `capabilities.rs`, `context.rs`, `errors.rs`, `invariants.rs`, `limits.rs`, `metadata.rs`, `policies.rs`, `provenance.rs`, `resolution.rs`, `result.rs`, `traits.rs`, `types.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
typed application data and explicit locale request
   ↓
Src Foundation interface composition
   ↓
presentation and review clients
~~~

# Scalability

No semantic limit is imposed on valid foundation public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact typed input and locale snapshot. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: no provider access beyond declared capability and no writing business records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedCapability`, `InvalidContext`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `requestId`, `localeRef`, `datasetEdition`, `capability`, `result`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Public boundary (NotRun). Two display profiles leave original Money bytes and posted/accounting states unchanged. For this module, compare closure over `capabilities.rs`, `context.rs`, `errors.rs`, `invariants.rs`, `limits.rs`, `metadata.rs`, `policies.rs`, `provenance.rs`, `resolution.rs`, `result.rs`, `traits.rs`, `types.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
