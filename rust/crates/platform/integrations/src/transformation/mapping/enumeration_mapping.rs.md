<!-- Transformation / enumeration mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the enumeration mapping contract for Integrations `transformation/mapping`. The planned target `src/transformation/mapping/enumeration_mapping.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1014.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For enumeration mapping, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Transformation / enumeration mapping
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible enumeration mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/transformation/mapping/enumeration_mapping.rs, use an isolated fixture for this contract: For enumeration mapping, preserve raw reference, source unit, schema edition and row outcome. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
