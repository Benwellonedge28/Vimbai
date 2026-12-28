# rates.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The percentage both provisions apply, and the rate for an age.

| Rule | Where it is tested |
| --- | --- |
| The percentage is applied exactly and rounded once, to the cent | `a_rate_is_applied_once_and_rounded_to_the_cent` |
| A rate that is not there is the default one; one that cannot be read is an error | `a_rung_the_ladder_does_not_name_falls_back`, `a_rate_that_cannot_be_read_is_an_error_and_not_the_default` |

**Contract:** TRUST6-050 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/rates.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pick exact pair/rate from approved source and valuation cut, preserve precision and version.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableRateMissing no implicit 1:1. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-050-A1

Known historical pair does not qualify a later missing quote. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Treat default rates as explicit non-authoritative input

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1aa8a88ccaa259d8879d48aa6ec32e46683d5e41`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables rate policy

**Typed input and preconditions:** Exact rate, effective cut, ruleset and stored/fallback classification; pinned helpers apply percentage and fallback..

**Required result:** Return exact pure proposal with explicit policy provenance; use no unqualified fallback for certified allowance.

**Failure/no-effect boundary:** No automatic ledger or AR effect; absent policy is not validated default.

**Acceptance cases (NotRun):**

- B113-16-A: 25 percent of USD80 yields USD20 proposal with no mutation.
- B113-16-B: Legacy fallback not accepted as effective protected policy without binding evidence.


## Provision rate basis qualification

### Ownership

This file owns the checked rate adapter for legacy provision calculations.

### Does not own

This file does not own FX quoting, contract amendment, policy approval or accounting postings.

### Invariants

Legacy rung converts invalid amounts to zero and substitutes a fallback for missing keys. Qualified projections must distinguish malformed, absent and approved explicit zero, and retain the historical governing policy edition for closed events. An approved fallback may apply only where that edition defines it.

### Integration

~~~text
Provision age and approved ladder edition
   ↓
Provision rate basis qualification
   ↓
Doubtful and general provision readers
~~~

### Scalability

Scan the configured ladder without a semantic limit on approved rules; reject resource-exhausted lookup as incomplete.

### Determinism

Bind exact age, governing ladder revision and effective policy date before lookup.

### Resource safety

Use exact decimal values and reject malformed input before multiplication; preserve legacy readback without promoting it.

### Errors

RateUnknown; InvalidRate; RuleEditionUnavailable.

### Serialization

Keep selected rung, exact percentage, explicit outcome and immutable governing edition alongside the source age.

### Testing

**Proposed; NotRun.** Record an item under R1 with an explicit zero rate. R2 supplies a positive rate but does not change historical R1. An absent rung without an approved fallback and a malformed rung both block qualification, with distinct reasons.

Provenance: pinned owner source, line 29; original design case `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#D`.
