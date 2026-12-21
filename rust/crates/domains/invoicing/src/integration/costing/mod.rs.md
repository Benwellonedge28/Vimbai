# Ownership

This file owns the integration / costing module surface contract for Invoicing `integration/costing`. The planned target `src/integration/costing/mod.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at pinned source line 1850.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Expose declared child interfaces: `cost_reference.rs`. Import is inert and cannot approve or move money.

Resolve scoped cost references from the owning service, separate from invoice price, exact sale amount or account recognition.

# Integration

```text
qualified owner-domain records and approved scoped access
   ↓
integration / costing module surface
   ↓
reporting, interoperability and cutover
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible integration / costing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Invoice price USD100 and owner-qualified cost USD60 remain independently scoped. USD60 related to another accepted line cannot affect margin for this line.

Shared acceptance context: Apply [R](../../../INVOICING-ACCEPTANCE-159.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
