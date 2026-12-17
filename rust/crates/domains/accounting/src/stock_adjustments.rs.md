# stock_adjustments.rs design contract

**Batch 064 implementation handoff reconciliation.** Preserve existing stock count adjustment behavior; cost-only corrections must not dispatch a stock count adjustment or change quantity. See [operation contracts](../../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-053 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/stock_adjustments.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume verified stock movement and qualified valuation, no direct edits to inventory owner or zero imputation.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StockValuationUnavailable blocks accounting effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-053-A1

Inventory observation arrives before valuation; no qualified posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
