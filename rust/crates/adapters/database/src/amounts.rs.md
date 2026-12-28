# amounts.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reading an amount from what a caller sent or from a stored record.

| Rule | Where it is tested |
| --- | --- |
| An amount that is not there may be zero; one that cannot be read is an error that names the record | `an_amount_that_cannot_be_read_is_an_error_and_a_missing_one_is_zero` |
| All digits of an amount are kept when it is read | `a_long_whole_number_sent_as_a_number_keeps_its_last_digits` |
| A blank is read as nothing given, so it is zero | `an_amount_that_cannot_be_read_is_an_error_and_a_missing_one_is_zero` |

**Contract:** TRUST6-002 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/amounts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Map canonical Common Money and currency metadata without performing business arithmetic or float conversion.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MoneyEncodingUnqualified cannot write adjusted value. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-002-A1

Signed exact amount and currency retain authorized value through write/read. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Qualified amount codec and distinct missing/null/zero

### Ownership

This file owns adapter representation of exact Common Money and amount-presence states.

### Does not own

This file does not own currency policies, rounding decisions, or recognition.

### Invariants

Legacy amount helpers accept numeric compatibility input and amount_or_zero conflates missing/null. Protected interfaces use versioned exact decimal encoding and retain explicit missing/null distinctions. Parse canonical text directly; if existing fixed wire scale cannot represent the value without rounding, refuse or negotiate a new approved encoding edition. Never silently adjust quantities.

### Integration

~~~text
Common exact amount and versioned schema
   ↓
Qualified amount codec and distinct missing/null/zero
   ↓
Scoped persistence and interoperability clients
~~~

### Scalability

Stream bounded records and reject unsupported individual precision without silently rounding a whole batch.

### Determinism

Fix codec version, representation and currency/scale before hashing or comparing decoded records.

### Resource safety

Use checked precision with exact Money; legacy convenience conversion is not qualified replay.

### Errors

PrecisionUnsupported, RequiredAmountMissing, NullNotAllowed.

### Serialization

Typed presence discriminant, exact decimal string and currency/codec revision.

### Testing

**Proposed; NotRun.** Round-trip 123456789012345678901.550001 plus distinct missing/null/zero; unsupported precision returns an error without preserving a changed number.

---

## Reconciled contract: amounts.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## amounts.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/amounts.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `9941b1974277eb25c87a7d838a22e01cefcd8077`. Full source inspected. Proposed interfaces require consumer reconciliation.

Own the database boundary conversion to common::Money, not currency semantics or arithmetic. Existing amount and stored_amount convert JSON Number through f64, default failed conversion to zero; stored_amount also defaults missing/null to zero. wire uses to_fixed(6). Preserve decimal string interoperability; inspect common Money and MONEY.md before fixing representation.

Proposed parse_amount(raw: &RawDecimal, policy: &AmountFieldPolicy, budget: &DecimalBudget) -> Result<Money, AmountFault>; encode_amount(value: &Money, policy: &AmountFieldPolicy) -> Result<String, AmountFault>. RawDecimal retains original lexical digits; if JSON parsing has already lost precision reject numeric input in strict mode rather than reconstructing it. Validate sign, digits, exponent and scale using checked arithmetic and configured allocation budgets before parsing. Required missing/null is Missing; optional absence becomes zero only under explicit field policy; invalid never becomes zero. Persist canonical exact decimal plus currency/unit and policy revision where schema requires them. Quantization belongs to accounting policy, not adapter: require explicit scale, rounding rule and residual handling; do not silently round on wire. Legacy six-place projection is versioned and rejected if loss would occur without approved rounding. No fixed business digit ceiling; budget failures are explicit and retryable with authorized resources.

Migration: inventory numeric versus string fields, preserve original bytes and provenance; already rounded values cannot be reconstructed, flag for reconciliation. Never alter posted balances silently. Consumers: read.rs and domain services; common Money authority and wire contracts pending inspection. Errors Missing, Invalid, PrecisionLost, ScaleViolation, BudgetExceeded, CorruptStoredAmount. Sanitize field identifiers and never log amounts by default.

Acceptance criteria:
1. Integer 9007199254740993 survives exact lexical ingestion.
2. Long decimal string round trips unchanged in value.
3. Missing required amount fails.
4. Explicit optional absence alone defaults to zero.
5. Malformed stored value quarantines record.
6. Lost numeric precision cannot be represented as exact.
7. Scale above six is preserved by exact profile.
8. Rounding requires named policy and residual evidence.
9. Huge exponent fails before allocation exceeds budget.
10. SQLite/PostgreSQL/wire round trips preserve value and unit.

Freeze gate: resolve canonical types, nested instructions and actual consumers; verify acceptance criteria and approve exact digest before freeze.
