## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contracts legacy agreement mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy agreement mapping contract in Common Contracts `compatibility`. Planned Rust target: `src/compatibility/legacy_agreement_mapping.rs`. See pinned Common Contracts design at source line 1326. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Map exact scoped source role and status, absent effect remains unknown. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Legacy records and wire formats
   ↓
Contracts legacy agreement mapping contract
   ↓
Contract migration and compatibility
~~~

# Scalability

No semantic limit is imposed on valid compatibility records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by snapshot edition, source namespace and stable compatible mapping. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged data without changing current reader versions; use bounded safe decoding and resumable checks.

# Errors

Use typed SchemaUnsupported / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `legacy_ref`, `original_version`, `mapping_rev`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Versioned mapping and staging (NotRun).** Import two matching total counts but assign one contract to wrong stable party and wrong clause edition. Block cutover despite valid format/checksum. Preserve original adapter output while classifying new results independently. Inject interruption before and after one authorized registry pointer update; recover exact original outcome without reactivating or mutating old snapshots. Verify the legacy agreement mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
