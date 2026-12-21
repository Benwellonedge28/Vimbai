# Ownership

This file owns the legacy signature headers contract for Webhooks `compatibility`. The planned target `src/compatibility/legacy_signature_headers.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1907.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1907](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1907).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. For legacy signature headers, use the established library or security-owner interface and current scoped policy. Do not design new cryptography or expose secret material; validation does not prove downstream application.

**File-specific invariant:** Owner-local read/record boundary preserves recorded historical representation profile and supplied review grade, not generation of headers or cryptographic operation. Distinguish supplied observation, qualified owner outcome and independent coverage; no authority, protected data or effect follows a catalogue/import.

# Integration

```text
sanitized operational data and bounded queue state
   ↓
legacy signature headers
   ↓
webhook operators and verification consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible legacy signature headers work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W05](../../WEBHOOKS-ACCEPTANCE-169.md#w05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock legacy profile descriptors share label but one lacks current evidence pointer; catalogue distinguishes historical metadata and supplied coverage without producing headers.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w05`. This is design qualification only; execution and owner acceptance remain NotRun.
