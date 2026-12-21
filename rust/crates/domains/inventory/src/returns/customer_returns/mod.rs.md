<!-- Returns customer returns interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped returns customer returns public surface, including return_completion.rs, returned_item.rs. The pinned owner design declares `src/returns/customer_returns/mod.rs` at line 1226.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Expose these mapped children: `condition_assessment.rs`, `restock_eligibility.rs`, `return_completion.rs`, `returned_item.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
recorded inspection, ownership and lot/serial evidence
   ↓
Returns customer returns interface boundary
   ↓
authorized quality status and traceability
~~~

# Scalability

No semantic limit is imposed on eligible returns / customer returns module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One recalled lot is held, including linked descendants. An unrelated lot of same product remains separately assessed; delivery receipt cannot remove the hold or certify safety. For returns customer returns, use the following isolated fixture assertion: Import the named documented public surface for return_completion.rs, returned_item.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
