# foreign_exchange.rs design contract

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
