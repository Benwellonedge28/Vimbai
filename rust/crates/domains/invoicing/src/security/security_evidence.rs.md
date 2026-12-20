<!-- Security Evidence evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the security evidence contract for Invoicing `security`. The pinned owner design declares `src/security/security_evidence.rs` at line 1741.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Security evidence carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
qualified owner-domain records and approved scoped access
   ↓
Security Evidence evidence shape
   ↓
reporting, interoperability and cutover
~~~

# Scalability

No semantic limit is imposed on eligible security evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results. Independently at this leaf, exercise the declared output fields: Keep the qualified SourceOwner for edition A. When edition B is staged but has no independent source result, return B as unqualified in Coverage; matching displayed values do not move the old evidence to B. Observe no owner write.
