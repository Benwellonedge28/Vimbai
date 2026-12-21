# Ownership

This file owns the integration / documents module surface contract for Invoicing `integration/documents`. The planned target `src/integration/documents/mod.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at pinned source line 1871.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Expose declared child interfaces: `document_reference.rs`. Import is inert and cannot approve or move money.

Bind invoice identity and revision to approved document references without inferring issuance or delivery from a render request.

# Integration

```text
qualified owner-domain records and approved scoped access
   ↓
integration / documents module surface
   ↓
reporting, interoperability and cutover
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible integration / documents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Rendering a draft produces a document artifact for its exact edition. An artifact for another invoice cannot mark the initial invoice delivered or issued.

Shared acceptance context: Apply [R](../../../INVOICING-ACCEPTANCE-159.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
