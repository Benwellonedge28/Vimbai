<!-- Src Statements Evidence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `source_digest_reference.rs`, `source_document_reference.rs`, `statement_import_receipt.rs`, `statement_provenance.rs`. The pinned owner design declares `src/statements/evidence/mod.rs` at line 920.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `source_digest_reference.rs`, `source_document_reference.rs`, `statement_import_receipt.rs`, `statement_provenance.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `source_digest_reference.rs`, `source_document_reference.rs`, `statement_import_receipt.rs`, `statement_provenance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized bank-source snapshots and reviewed imports
   ↓
Src Statements Evidence interface composition
   ↓
versioned external observation intake
~~~

# Scalability

No semantic limit is imposed on eligible statements / evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. For this module, compare closure over `source_digest_reference.rs`, `source_document_reference.rs`, `statement_import_receipt.rs`, `statement_provenance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
