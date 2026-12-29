## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The terms of one revision.

# Ownership

This file owns the terms module surface contract in Common Contracts `terms`. Planned Rust target: `src/terms/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 520. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contractual_term`, `express_term`, `implied_term_reference`, `incorporated_term`, `mandatory_term_reference`, `negotiated_term`, `optional_term`, `standard_term`, `term_category`, `term_dependency`, `term_effectivity`, `term_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Scoped contract evidence and classification
   ↓
terms module surface
   ↓
Term qualification
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `category`, `basis`, `edition`, `valid_interval`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-A](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) (NotRun). Use matching display labels and wrong source edition/party; reject without mutation. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L520) declares this planned module, not an active implementation. Extend [D145-A](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) using isolated synthetic fixtures only.

An alternate annex replaces terms only in qualified R2. R1 retains historical operative terms and lookups under its own edition.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
