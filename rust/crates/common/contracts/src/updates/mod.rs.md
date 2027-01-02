## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the updates module surface contract in Common Contracts `updates`. Planned Rust target: `src/updates/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 1344. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `definition_update`, `schema_update`, `snapshot_activation`, `template_update`, `update_compatibility`, `update_manifest`, `update_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Approved versioned schema/definition artifacts
   ↓
updates module surface
   ↓
Atomic activation gate
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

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

See [D145-G](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-g) (NotRun). Hold row totals invariant while changing one source mapping; reject activation and retain original. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L1344) declares this planned module, not an active implementation. Extend [D145-G](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-g) using isolated synthetic fixtures only.

A candidate registry with equal counts and wrong party edition fails activation. Old readers retain the exact frozen snapshot.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
