# Ordered management-account arithmetic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `management-accounts-prepare`.

| Rule | Where it is tested |
| --- | --- |
| Every item of revenue and of cost counts, whatever its name | `the_accounts_of_a_quarter` |
| Debts of 0 and debts that were not sent are two things | `no_debts_and_debts_not_sent_are_two_things` |
| Without revenue there is no margin | `without_revenue_there_is_a_loss_and_no_margin` |
| Every digit is kept, and an unreadable figure is refused | `a_long_item_keeps_its_cent_and_an_unreadable_one_is_refused` |

Pinned source: [rust/crates/calculations/ratios_statements/src/management_accounts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/management_accounts.rs). Git blob `04bb38b9a4179d02d7ab46dfe984c485ca38bc88`.

**Observed at the pin.** Ordered pairs all contribute to totals but keyed lookup first match. COGS uses keyed and EBITDA all costs. Missing current liability zero in balance sheet but working-capital block uses1; explicit zero guarded.

**Implementation and preservation contract.** Keep missing vs explicit zero and duplicate data semantics, no certified owner balance.

**Acceptance and floor.** Assets200 and absent gives WC199 ratio200 with liability total0; explicit zero yields WC200 ratio0; duplicate COGS fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Do not fill omitted liabilities

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `04bb38b9a4179d02d7ab46dfe984c485ca38bc88`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ratios Statements aggregates mapped facts; Accounting owns mapping.

**Typed input and preconditions:** Stable SourceLineIds, typed exact lines, Currency, MapRevision and ExpectedInputKinds.

**Required result:** Sum distinct mapped lines; explicit zero liabilities yields exact working capital equal to assets and undefined current ratio. Missing liabilities returns MissingInput for both.

**Failure/no-effect boundary:** Duplicate ID with any payload blocks qualification; do not use display name or first-hit lookup as canonical identity.

**Acceptance cases (NotRun):**

- B103-18-A: Assets 200 plus explicit liabilities zero yields working capital 200; absent liabilities does not.
- B103-18-B: Two unique mapped COGS records sum, but duplicate source ID fails prior to aggregation.


## Management accounts compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of management accounts. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/management_accounts.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Ordered pairs all contribute to totals but keyed lookup first match. COGS uses keyed and EBITDA all costs. Missing current liability zero in balance sheet but working-capital block uses1; explicit zero guarded. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Management accounts compatibility and qualified results
   ↓
Scoped management accounts compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Assets200 and absent gives WC199 ratio200 with liability total0; explicit zero yields WC200 ratio0; duplicate COGS fixture. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
