# Duplicate carrier evidence with distinct receipts

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-051-STOCK-TRANSFER-HANDOFF.md) · [Source trace](../../BATCH-051-SOURCE-TRACE.md).

**Scope and design owners:** [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md) · [WORKFLOW-DESIGN.md](../../../rust/crates/domains/workflow/WORKFLOW-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Same external summary covers both independently scoped receipt IDs

**Decision / exact output:** Link summary once to evidence collection

**Qualification and no-effect condition:** Dedup transport evidence, not qualified unit identities

**Legacy compatibility:** Preserve source digest and both child links

## Acceptance cases

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-01: operation-control

Execute the documented control fixture and independently compare exact output and forbidden effects.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-02: custody-leg-gap

Withhold the decisive source, transit or destination leg or receipt and supply a neighboring status. No half-movement completion or unexplained quantity introduction.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-03: partial-and-remainder

Admit only a strict eligible subset at one stage or remove decisive evidence for the remainder. Preserve exact residual custody and do not normalize held stock to saleable.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-04: issuer-and-scope

Substitute similar-looking input using a wrong Book, site, lot, serial, classification or actor. Require the specified bound evidence and exact scope.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-05: restart-original

Interrupt before any possible commit and separately after possible commit but before receipt. Resolve original identity with independent owner proof; no fresh IDs or double quantity.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-06: unknown-not-loss

Remove the decisive tracking, inspection or qualified cost proof while other counts display normally. Preserve uncertainty/hold; no automatic loss, compensation or posting.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-07: stale-version

Advance the source slice, active owner generation or approval after preparation. Prior approval does not authorize a new scope or duplicate transition.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-08: frozen-custody

Introduce a later movement or late-known eligible correction. Preserve original count/cut and reconcile a linked successor only where qualified.

### B051-liab-duplicate-carrier-evidence-with-distinct-receipts-09: legacy-and-negative-readback

Verify relevant legacy interaction remains compatible, independently checking no unauthorized journal, fund movement, external instruction or stock change.
