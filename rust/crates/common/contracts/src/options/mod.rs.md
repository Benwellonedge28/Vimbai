## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the options module surface contract in Common Contracts `options`. Planned Rust target: `src/options/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 1059. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contractual_option`, `exercise_condition`, `exercise_period`, `extension_option`, `option_expiration`, `option_validation`, `purchase_option`, `renewal_option`, `termination_option`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Approved term and holder evidence
   ↓
options module surface
   ↓
Contract options views
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid options records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `option_ref`, `holder_ref`, `window`, `term_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) (NotRun). Compare required, delivered and accepted exact portions with independent cash and receipt status. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L1059) declares this planned module, not an active implementation. Extend [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) using isolated synthetic fixtures only.

Compose option holder, condition and cutoff as separate typed results; qualifying a proposal may not create an invoice, settlement or owner action.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
