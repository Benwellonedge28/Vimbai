# read.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| `seconds` reads a moment and is the only reader that answers a binary fraction; `count` reads a whole number of things; an amount is read with `money`. Until 2026-12-27 one reader, `number`, served all three | `the_repository_works_out_every_figure_exactly` in `rust/xtask/src/exact_amounts.rs` |

**Contract:** TRUST6-018 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/read.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Return exact-cut authorized view and distinguish absent row from corrupt/unavailable data.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseReadIncomplete forbids false empty success. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-018-A1

Required row unreadable within otherwise valid scan; result incomplete and no qualified pagination claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Read source evidence

### Ownership

This file owns scoped contract and observable outcome at fn refused.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

A protected read distinguishes malformed, absent, withheld, explicit null and zero; default only when registered semantics allow it. Pinned source observation: Compatibility helpers support defaults and optional parsing.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Read source evidence
   ↓
Caller or reviewer of the scoped result
~~~

### Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

### Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence. Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

### Testing

**Proposed; NotRun.** SR06 (NotRun): Migrate identical total but missing record, changed precision or unknown schema Expected: Block activation until scoped ID and exact-value coverage agrees.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.

---

## Reconciled contract: read.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## read.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/read.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `5c66b3c731a7f6bb6ea3dce14f131a2f9f9c286e`. Full source inspected. Proposed interfaces require consumer reconciliation.

Own shared payload extraction, not authorization or database queries. Existing flag defaults false, maybe_flag conflates wrong type and absence, required accepts empty string, key_under chooses first non-null alias, whole casts u64 to u32, number accepts floating strings including nonfinite values, amounts substitutes zero for invalid elements, decimal returns unvalidated text. text delegates common::normal::payload_text. Preserve legacy helpers only for explicitly compatible non-authoritative callers.

Proposed FieldState<T> = Missing | Null | Present(T); read_field<T>(payload: &ValidatedObject, field: &FieldSpec<T>, budget: &ReadBudget) -> Result<FieldState<T>, FieldFault>. Schema declares allowed aliases, type, nullability, normalization, default and sensitivity. Resolve all supplied aliases; reject conflicting values, accept identical canonical values only when schema allows. Validate object and duplicate keys at decode boundary. Use checked integer conversion; distinguish malformed from overflow; reject nonfinite approximations. IDs remain strings with leading zeros; never coerce booleans to identity. Required text validates nonblank under field policy without changing meaningful content. Optional filters reject malformed input rather than widening results. Financial amounts delegate amounts.rs with original lexemes; array conversion is all-or-nothing, reports failing index, enforces byte/item/work budgets and avoids cloning entire input. Exact decimal rates use common numeric authority. Sync cursors use checked integral types, not f64.

Errors carry stable code and schema field path, not raw secrets. Stored corruption differs from client invalidity; do not authorize from defaulted flags. Integrate query.rs, common normalization, domain schemas and API decoding; audit all callers before removing compatibility functions. No implicit database mutation. Safe Rust; configurable limits and deterministic errors.

Acceptance criteria:
1. u32 overflow rejects rather than wraps.
2. Missing, null and invalid boolean differ.
3. Conflicting aliases reject.
4. Leading-zero identifier survives.
5. Nonfinite numeric input rejects.
6. Invalid amount array element fails whole array.
7. Malformed filter never broadens result.
8. Cursor above f64 exact range remains exact.
9. Budget failure returns no partial values.
10. Diagnostics identify field/index without exposing secrets.

Freeze gate: resolve canonical types, nested instructions and actual consumers; verify acceptance criteria and approve exact digest before freeze.
