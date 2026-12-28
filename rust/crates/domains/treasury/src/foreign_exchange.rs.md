# foreign_exchange.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Conversions and hedges at the rate the caller sends, in exact decimals, and a table of example rates.

| Rule | Where it is tested |
| --- | --- |
| A conversion needs `rate`, above zero. Until 2026-12-26 the example table was used | `a_conversion_uses_the_rate_that_was_sent_and_never_guesses_one` |
| The table says that its rates are examples | `the_table_is_base_usd_and_says_that_it_is_an_example` |
| A hedge needs `spot_rate`. Its possible loss is an amount; until 2026-12-26 it was 100 times too large | `a_hedge_measures_what_the_uncovered_part_is_exposed_to`, `a_hedge_ratio_above_one_is_refused` |

**Batch 070 implementation handoff reconciliation.** Preserve fixed-table preview behavior; the table is not proof of rate actually executed, bank settlement or an authorized measurement source. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-101 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/foreign_exchange.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind quote direction, tenor, current coverage of exposures and exact Money; consume qualified FX analysis without trading.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryQuoteInapplicable refuses unsupported basis. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-101-A1

Spot quote cannot qualify forward exposure under absent methodology. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Cutoff-pinned translation versus fixed-rate preview

### Ownership

This file owns presentation of Treasury valuation inputs and the reproducible translated view.

### Does not own

This file does not own the authoritative market observation, currency rounding rules, trades, hedges, Accounting recognition or Ledger effects.

### Invariants

The legacy fixed table and caller-echoed rate_date remain a preview, never date-specific evidence. A qualified view pins source and target units, direction, observation timestamp, evidence revision and valuation cutoff. Replay historical views with the original rate revision and valuation/rounding policy. Do not apply a rate observed after the cutoff or join a reverse pair without an explicit authority-approved basis; do not synthesize unity for missing different-currency rates. Retain original balances separately.

### Integration

~~~text
Currency-tagged balances and qualified market observations
   ↓
Treasury cutoff-bound value view
   ↓
Liquidity and exposure reports
~~~

### Scalability

Translate deterministic scoped pages with a frozen coverage denominator; a missing relevant currency makes the aggregate incomplete.

### Determinism

Rerunning with the same scoped amounts, exact directional rate, cutoff and rounding revision gives the same view. A later rate yields a new view edition.

### Resource safety

Use safe Rust and Common exact money rules. Expose only authorized balance/rate references and label projected views explicitly.

### Errors

RateMissing, RateOutsideCut, RateDirectionMismatch and PrecisionUnsupported cannot present a qualified consolidated amount.

### Serialization

Record base/quote currency in explicit units, exact dated rate, owner and evidence revision, cutoff, each source balance and projected amount.

### Testing

**Proposed; NotRun.** USD 100 and EUR 100 produce a USD 220 view at independently qualified 1.20 USD/EUR; an echoed date with only a fixed preview does not. A 1.30 rate after the cut cannot revise the USD 220 edition or imply a trade.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/foreign_exchange.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 585; direct owner-local child documentation verified: rates/mod.rs, conversion/mod.rs, exposure/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Foreign exchange root exposes rate, exposure and hedge references with typed currency direction and edition; does not perform a trade or assume an absent observation.

Proposed acceptance (NotRun): Synthetic foreign exposure E has A currency but only a mock rate descriptor for B-to-C; view retains E with rate unavailable; no converted value or trade.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#n` (NotRun).

### Ownership

This file owns the foreign exchange module surface contract for Treasury `foreign_exchange`. The planned target `src/foreign_exchange/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 585.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Use approved source, quote direction, exact value and cutoff; missing rate does not equal 1. Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Expose declared child interfaces: `conversion/`, `exposure/`, `rates/`. Import is inert and cannot approve or move money. Keep the [existing flat module](foreign_exchange.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified FX source and scoped exposure facts
   ↓
foreign exchange module surface
   ↓
converted analytical view and hedging review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible foreign exchange module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `QuoteUnavailable`, `QuoteDirectionMismatch`, `ExposureUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `QuoteRef`, `QuoteDirection`, `CurrencyPair`, `QuoteEdition`, `AsOf`, `SourceAmount`, `ConvertedView`, `ExposureRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../TREASURY-ACCEPTANCE-157.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
