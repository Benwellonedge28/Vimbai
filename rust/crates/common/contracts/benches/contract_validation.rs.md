# Ownership

This file owns the contract validation contract in Common Contracts `benches`. Planned Rust target: `benches/contract_validation.rs`. See pinned [Common Contracts design](../CONTRACTS-DESIGN.md) at pinned source line 1513. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Measure structural/semantic/evidence checks separately. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Time validation-only processing against a stable diagnostic oracle with independently bad scope and version inputs.

# Integration

```text
Seeded approved synthetic agreement fixtures
   ↓
contract validation
   ↓
Correctness-checked performance
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid benches records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned fixture/contract edition and stable diagnostic identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated expected results and bounded synthetic workloads; no live owner actions.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CutoffUnknown / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `fixture_ref`, `pin`, `scope`, `scale`, `measurement`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): A valid revision has no blocking diagnostic; a record with wrong owner and unsupported revision needs both named diagnostics. A shortcut emitting one diagnostic is not comparable.

Shared acceptance context: See [D145-H](../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-h) (NotRun). Compare full qualified results before timing and preserve typed failure states. Include one explicit violation of the file-level invariant and compare scoped outcomes.
