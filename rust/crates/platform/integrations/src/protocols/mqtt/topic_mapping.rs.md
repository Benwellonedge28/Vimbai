<!-- Integrations topic mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the topic mapping contract for Integrations `protocols/mqtt`. The planned target `src/protocols/mqtt/topic_mapping.rs` appears in the pinned master at source line 870.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For topic mapping, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Integrations topic mapping
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible topic mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting. Separately verify this topic mapping read model reports unavailable rather than making an unqualified owner result appear complete.

## Placement boundary clarification (NotRun)

This is an inert protocols / mqtt metadata contract only. It preserves the original source evidence and independently stated outcome, does not execute transport, network, credential, security or communication actions, and does not establish owner effects. Two synthetic MQTT catalogue topic descriptions share a label with different source reference editions. Preserve both exact editions.
