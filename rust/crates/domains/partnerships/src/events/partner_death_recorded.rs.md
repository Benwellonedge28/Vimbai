<!-- Partner Death Recorded evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the partner death recorded contract for Partnerships `events`. The pinned owner design declares `src/events/partner_death_recorded.rs` at line 2315.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. For partner death recorded, use the scoped stable reference and effective relationship interval; shared name or membership does not grant power or prove a balance.

# Integration

~~~text
versioned legacy records and original operation evidence
   ↓
Partner Death Recorded evidence boundary
   ↓
storage adapter, recovery and migration review
~~~

# Scalability

No semantic limit is imposed on eligible partner death recorded work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals. At the partner death recorded boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. Compare the independent source result, not an inferred write.
