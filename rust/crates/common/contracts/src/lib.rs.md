## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate root. The terms of an agreement say what was agreed and decide nothing else: nothing here posts, bills or reads a clock. A condition with no evidence is unresolved and never switches an obligation on. Its first user is the terms of a sale paid over several months, in `rust/crates/platform/books/src/configuration/sale_terms.rs`.

# Ownership

This file owns the lib contract in Common Contracts `src`. Planned Rust target: `src/lib.rs`. See pinned [Common Contracts design](../CONTRACTS-DESIGN.md) at source line 413. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Expose reusable typed contracts without duplicating writable Domain Contracts or initiating executions, notices or transfers. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Qualified contract values and independent authorities
   ↓
lib
   ↓
Common Contracts public types
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid src records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `schema_rev`, `scope`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-A](../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) (NotRun). Use matching display labels and wrong source edition/party; reject without mutation. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L413) declares this planned module, not an active implementation. Extend [D145-A](../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-a) using isolated synthetic fixtures only.

Compose scoped contract validators with inactive owner ports. A wrong-Book record yields mismatch; initialization has no action effect.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
