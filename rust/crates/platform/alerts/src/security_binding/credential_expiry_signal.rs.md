# Ownership

This file owns the credential expiry signal contract for Alerts `security_binding`. The planned target `src/security_binding/credential_expiry_signal.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1544.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1544](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1544).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For credential expiry signal, use the established library or security-owner interface and current scoped policy. Do not design new cryptography or expose secret material; validation does not prove downstream application.

**File-specific invariant:** Credential-expiry notification metadata carries only opaque independently supplied owner status and exact referenced edition; no credential contents, validation or expiry detection is owned. Missing report remains Unknown.

# Integration

```text
approved rule and allowed evidence projection
   ↓
credential expiry signal
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible credential expiry signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture status descriptor names opaque reference C2 and expired observation refers C1. C2 remains unknown; no credential material or operation.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
