<!-- Integrations queue binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the queue binding contract for Integrations `protocols/amqp`. The planned target `src/protocols/amqp/queue_binding.rs` appears in the pinned master at source line 877.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For queue binding, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Integrations queue binding
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible queue binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting. Separately verify this queue binding read model reports unavailable rather than making an unqualified owner result appear complete.

## Placement boundary clarification (NotRun)

This is an inert protocols / amqp metadata contract only. It preserves the original source evidence and independently stated outcome, does not execute transport, network, credential, security or communication actions, and does not establish owner effects. A synthetic AMQP queue catalogue record has declared name and absent observation status. Retain the missing status separately.
