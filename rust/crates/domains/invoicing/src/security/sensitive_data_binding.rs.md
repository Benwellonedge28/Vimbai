# Ownership

This file owns the sensitive data binding contract for Invoicing `security`. The planned target `src/security/sensitive_data_binding.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at source line 1740.

Exact owning design pin: [rust/crates/domains/invoicing/INVOICING-DESIGN.md:1740](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L1740).

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Carry sensitive data binding with the exact named security record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

**File-specific invariant:** Sensitive invoice metadata descriptor retains opaque classification and source schema edition only, not personal data, actual access or credential operations. Acceptance uses only inert synthetic records, never actual network, authority change, business effects, credentials or source migration.

# Integration

```text
qualified owner-domain records and approved scoped access
   ↓
sensitive data binding
   ↓
reporting, interoperability and cutover
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible sensitive data binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R](../../INVOICING-ACCEPTANCE-159.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Record I1/v1 marked confidential and v2 classification unknown; show metadata only, no invoice values, identities or content.

Original acceptance trace: `rust/crates/domains/invoicing/INVOICING-ACCEPTANCE-159.md#r`. This is design qualification only; execution and owner acceptance remain NotRun.
