<!-- Resource Requirements scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource requirements contract for Partnerships `workloads`. The pinned owner design declares `src/workloads/resource_requirements.rs` at line 2523.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. For resource requirements, pin the workloads record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

# Integration

~~~text
versioned legacy records and original operation evidence
   ↓
Resource Requirements scoped contract
   ↓
storage adapter, recovery and migration review
~~~

# Scalability

No semantic limit is imposed on eligible resource requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals. File-specific observation to verify: For resource requirements, pin the workloads record, scope and business-effective interval. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
