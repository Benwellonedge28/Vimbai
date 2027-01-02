## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Update Manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the update manifest contract in Common Contracts `updates`. The pinned owner design declares `src/updates/update_manifest.rs` at line 1348.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Bind exact targeted data and base/version scope. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved versioned schema/definition artifacts
   ↓
Update Manifest
   ↓
Atomic activation gate
~~~

# Scalability

No semantic limit is imposed on valid updates records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by snapshot edition, source namespace and stable compatible mapping. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged data without changing current reader versions; use bounded safe decoding and resumable checks.

# Errors

Use typed SchemaUnsupported / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `package_ref`, `base_ref`, `target_ref`, `manifest_ref`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Versioned mapping and staging (NotRun). Import two matching total counts but assign one contract to wrong stable party and wrong clause edition. Block cutover despite valid format/checksum. Preserve original adapter output while classifying new results independently. Inject interruption before and after one authorized registry pointer update; recover exact original outcome without reactivating or mutating old snapshots. File-specific assertion: Bind exact targeted data and base/version scope. Use synthetic typed records only; verify no owner mutation is inferred from this result.
