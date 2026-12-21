# Ownership

This file owns the isolation module surface contract for Alerts `isolation`. The planned target `src/isolation/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1626.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1626](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1626).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `book_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `personal_scope_binding.rs`, `platform_scope_binding.rs`, `resource_isolation_binding.rs`, `scoped_alert_repository.rs`, `scoped_evaluation_state.rs`, `scoped_rule_repository.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Isolation facade declares local scope and independent verification result interfaces without exposing other scoped records or counts. Missing qualification withholds data. Direct owner-local child contracts: `book_scope_binding.rs.md`, `isolation_context.rs.md`, `isolation_verification.rs.md`, `organisation_scope_binding.rs.md`, `personal_scope_binding.rs.md`, `platform_scope_binding.rs.md`, `resource_isolation_binding.rs.md`, `scoped_alert_repository.rs.md`, `scoped_evaluation_state.rs.md`, `scoped_rule_repository.rs.md`, `scoped_statistics.rs.md`, `tenant_scope_binding.rs.md`.

# Integration

```text
approved rule and allowed evidence projection
   ↓
isolation module surface
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible isolation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy Book A and B alerts share label. B request has A scope qualification only; facade refuses and exposes no A values.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
