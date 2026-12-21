# Ownership

This file owns integrated acceptance for the 581 new Investment companions pinned at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. These are proposed runtime scenarios, not completed implementation.

# Does not own

This file does not own legal conclusions, authorization policy approval, funds movement, runtime activation or decisions reserved for Equity, Accounting and Ledger.

# Invariants

At the pin, [Advisory portfolios.rs](../../calculations/advisory/src/portfolios.rs) documents fixed 8% fund return and 2% tracking error. Retain legacy response semantics without presenting synthetic results as measured. Use existing Calculation, Accounting and Ledger Services authority rather than treating Investment views as independent measurement or posting. Investment has no implemented crate at this pin.

# Integration

```text
Pinned owner contracts, fixtures and legacy outputs
   ↓
Investment independent acceptance
   ↓
implementation and upgrade gate
```

Implement in phases: qualified instrument/position identity and owner evidence; observed transactions and settlement; valuations and performance; approved policy, migration and regression. Never activate a migrated writer before matching independently verified owner evidence.

# Scalability

No semantic limit is imposed on legitimate amounts of records or eligible quantities. Measure representative workloads with policy-limited buffers and explicit continuation.

# Determinism

Pin rule edition, effective/recorded time, scopes and exact fixture arithmetic. Persist seeds and compare original and corrected editions separately.

# Resource safety

Use isolated stores and owner fakes based on approved contracts; do not transfer funds or alter external registers in tests.

# Errors

Track NotRun, Blocked, Failed and Passed distinctly. A passing documentation gate does not promote a proposed runtime fixture.

# Serialization

Serialize fixture scope, issuer/class and interest identities, exact units/rational denominators, source edition and owner receipt kind. Missing or unavailable is never zero.

# Testing

## Handoff qualification

D139-A: repeated tickers across venues retain separate issue IDs; legal-owner change does not transfer history implicitly.

Pinned owner: `rust/crates/domains/investment/INVESTMENT-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D139-A

**Scope and position identity (NotRun).** Two instruments reuse ticker X in different markets; require matching issuer, issue and venue identity, not ticker. In a Book profile transition, retain exactly the approved stable positions without new permissions. Check Personal, Household, Community, Hustle, Sole Trader and Company. A separate legal owner has isolated position history and no automatic transfer.

## D139-B

**Observed acquisition, settlement and costs (NotRun).** Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money.

## D139-C

**Return and exposure coverage (NotRun).** Replay legacy advisory response with fixed 8% fund return and 2% tracking error unchanged. It does not qualify as measured. Qualified case: beginning fair value USD100, independently confirmed end USD110, no flows, same currency and approved period method yields 10%; removing end evidence yields unavailable, not 8%, 0% or 10%. Holding ZWG with no valid FX is shown separately rather than combined.

## D139-D

**Risk, mandate and hypothetical proposals (NotRun).** For a fully covered same-basis portfolio value USD100 with USD35 scoped issuer exposure, compare with an authorized 30% concentration limit and flag breach. A synthetic stress or rebalance outcome stays a proposal. Infeasible constraints produce Infeasible; no proposed or approved outcome can submit an order. Missing denominator leaves qualification unresolved.

## D139-E

**Appraisal and capital stages (NotRun).** Budget owner approves USD1000, contract owner verifies USD600 committed, cash owner confirms USD400 deployed under the same scope. Preserve all three facts distinctly; do not report full deployment or completed benefits. Appraisal compares frozen cashflow/rate editions and labels scenario assertions independently from realized returns.

## D139-F

**Institutional and user views (NotRun).** Community records show USD100 pledged and USD60 independently confirmed received, of which USD40 has confirmed investment allocation. Show USD40 investment and do not promote the unpaid pledge. Restricted holdings remain restricted in every profile; household ownership/custody and endowment policy changes add no member, trading, withdrawal or Book authority.

## D139-G

**Offline recovery and official financial effects (NotRun).** Capture external transaction receipt while offline with policy revision 4. Current owner rejects application in revision 5; retain unconfirmed observation but no authoritative mutation. If a separate operation did commit before response loss, resolve original ID exactly once. A corresponding Accounting proposal is not posting; require matched durable Ledger Services receipt. Replay while preserving the historic cutoff.

## D139-H

**Migration, query and reproducibility (NotRun).** With unchanged row counts and quantities, reassign one legacy holding to a wrong issue ID; reject cutover even if valuation totals match. Keep legacy wire values but qualify exact values only from explicit evidence. Authorization revocation interrupts resumed page without silently changing its population. Benchmark seeds, vintages and full expected results independently of elapsed time.
