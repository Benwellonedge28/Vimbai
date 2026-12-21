<!-- Invoicing regulatory requirements contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the regulatory requirements contract for Invoicing `integration/compliance`. The planned target `src/integration/compliance/regulatory_requirements.rs` appears in the pinned master at source line 1866.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Carry regulatory requirements with the exact named integration / compliance record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified owner-domain records and approved scoped access
   ↓
Invoicing regulatory requirements contract
   ↓
reporting, interoperability and cutover
~~~

# Scalability

No semantic limit is imposed on eligible regulatory requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results. Verify the regulatory requirements result tracks its own scoped evidence; an unavailable owner result stays unresolved.
