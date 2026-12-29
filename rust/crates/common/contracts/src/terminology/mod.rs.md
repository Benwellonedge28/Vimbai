## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the terminology module surface contract in Common Contracts `terminology`. Planned Rust target: `src/terminology/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 510. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contextual_meaning`, `defined_term`, `definition_scope`, `external_definition_reference`, `term_definition`, `terminology_validation`, `terminology_version`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Approved definitions and locally scoped meaning
   ↓
terminology module surface
   ↓
Contract term resolution
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid terminology records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `scope`, `revision`, `definition_kind`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-A](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) (NotRun). Use matching display labels and wrong source edition/party; reject without mutation. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L510) declares this planned module, not an active implementation. Extend [D145-A](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) using isolated synthetic fixtures only.

An equal term label has separately versioned definitions in two editions. Render approved R1 under its original definition without adopting R2.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
