<!-- Migration / migration receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the migration receipt contract for Invoicing `migration`. The planned target `src/migration/migration_receipt.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at source line 2193.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Migration receipt carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
qualified owner-domain records and approved scoped access
   ↓
Migration / migration receipt
   ↓
reporting, interoperability and cutover
~~~

# Scalability

No semantic limit is imposed on eligible migration receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Migration receipt carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. The latter must retain prior qualified state and cannot grant authority. Lose the first reply, replay under the original operation ID, then submit contrasting evidence under the same ID; re-read the original outcome and reject the conflict without a second mutation.
