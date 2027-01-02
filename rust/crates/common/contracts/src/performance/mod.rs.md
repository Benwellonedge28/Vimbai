## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What has been performed.

# Ownership

This file owns the performance module surface contract in Common Contracts `performance`. Planned Rust target: `src/performance/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 689. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `acceptance_criteria`, `alternative_performance`, `deliverable`, `delivery_terms`, `fulfilment_reference`, `inspection_requirement`, `milestone`, `partial_performance`, `performance_evidence`, `performance_requirement`, `performance_standard`, `performance_status`, `performance_validation`, `quality_requirement`, `service_level_terms`, `substitute_performance`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Qualified provider and recipient evidence
   ↓
performance module surface
   ↓
Contract performance descriptions
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid performance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `obligation_ref`, `deliverable_ref`, `quantity`, `unit`, `outcome`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) (NotRun). Compare required, delivered and accepted exact portions with independent cash and receipt status. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L689) declares this planned module, not an active implementation. Extend [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) using isolated synthetic fixtures only.

Represent ten required, seven performed, six accepted and four outstanding including one pending. No payable or financial effect follows from recording them.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
