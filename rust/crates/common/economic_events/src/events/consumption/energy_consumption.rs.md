## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Energy consumption in economic events; planned design only, no implementation claimed. -->

# Ownership

This file owns the energy consumption rule and qualification boundary within events. The pinned owner design declares `src/events/consumption/energy_consumption.rs` at line 568.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Use owner-accepted meter/period coverage without extrapolation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. For synthetic readings 5 and 8 kWh over nonoverlapping intervals, admitted usage is 13 kWh at same basis. Missing interval remains a coverage shortfall, not zero consumption.

# Integration

~~~text
Owners of qualified use records
   ↓
Energy consumption in economic events
   ↓
Consumption descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/consumption records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `resource_ref`, `quantity_unit`, `period`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** For synthetic readings 5 and 8 kWh over nonoverlapping intervals, admitted usage is 13 kWh at same basis. Missing interval remains a coverage shortfall, not zero consumption.
