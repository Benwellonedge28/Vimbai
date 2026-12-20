<!-- Validation Binding typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation binding contract for Integrations `import/execution`. The pinned owner design declares `src/import/execution/validation_binding.rs` at line 1563.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For validation binding, record the import / execution fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Validation Binding typed evidence
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible validation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting. For this typed boundary: Provide independently qualified `source_row_id` for prior `mapping_revision` A and an unavailable source for B. The reported `row_status` for B remains unqualified; A and its evidence remain unchanged. Use a local synthetic fixture; observe no source writes.
