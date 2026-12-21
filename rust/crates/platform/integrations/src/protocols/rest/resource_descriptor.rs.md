<!-- Resource Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource descriptor contract for Integrations `protocols/rest`. The pinned owner design declares `src/protocols/rest/resource_descriptor.rs` at line 826.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For resource descriptor, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Resource Descriptor
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible resource descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting. At the resource descriptor boundary, verify that for resource descriptor, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. Record unfinished coverage separately.

## Placement boundary clarification (NotRun)

This is an inert protocols / rest metadata contract only. It preserves the original source evidence and independently stated outcome, does not execute transport, network, credential, security or communication actions, and does not establish owner effects. Two synthetic REST resource catalogue entries with identical display names have different declared resource IDs and editions. Keep both.
