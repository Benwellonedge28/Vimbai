<!-- Migration / historical document snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical document snapshot contract for Invoicing `migration`. The planned target `src/migration/historical_document_snapshot.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at source line 2189.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Pin historical document snapshot with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
qualified owner-domain records and approved scoped access
   ↓
Migration / historical document snapshot
   ↓
reporting, interoperability and cutover
~~~

# Scalability

No semantic limit is imposed on eligible historical document snapshot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Pin historical document snapshot with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. The latter must retain prior qualified state and cannot grant authority. Omit the final source page or change the cutoff mid-read; assert incomplete or stale instead of a verified zero or complete total.
