<!-- Actuarial Data Export scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial data export contract for Pensions `interoperability/exports`. The pinned owner design declares `src/interoperability/exports/actuarial_data_export.rs` at line 2254.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. For actuarial data export, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty.

# Integration

~~~text
scoped legacy records with checkpoint and overlay provenance
   ↓
Actuarial Data Export scoped contract
   ↓
migration, recovery and verification owners
~~~

# Scalability

No semantic limit is imposed on eligible actuarial data export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change. File-specific observation to verify: For actuarial data export, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
