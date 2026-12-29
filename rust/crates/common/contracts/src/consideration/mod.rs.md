## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What is given for what.

# Ownership

This file owns the consideration module surface contract in Common Contracts `consideration`. Planned Rust target: `src/consideration/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 550. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `consideration`, `consideration_adjustment`, `consideration_validation`, `contingent_consideration`, `deferred_consideration`, `gratuitous_arrangement`, `mixed_consideration`, `monetary_consideration`, `nominal_consideration`, `nonmonetary_consideration`, `variable_consideration`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Qualified owner amount/quantity facts
   ↓
consideration module surface
   ↓
Contract consideration descriptors
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid consideration records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `leg_ref`, `scope`, `amount_or_units`, `basis`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L550) declares this planned module, not an active implementation. Extend [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) using isolated synthetic fixtures only.

Keep proposed value and observed receipt distinct. Old R2 assent cannot qualify R3 consideration or apply payment.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
