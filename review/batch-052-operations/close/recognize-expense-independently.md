# Recognize expense independently

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-052-PARTIAL-FULFILLMENT-HANDOFF.md) · [Source trace](../../BATCH-052-SOURCE-TRACE.md).

**Scope and design owners:** [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** Qualified cost basis, approved period and Accounting intent

**Decision / exact output:** Potential USD4.50 recognized COGS

**Qualification and no-effect condition:** Require classification approval and independent durable posting proof for posted state

**Legacy compatibility:** No stock replay

## Acceptance cases

### B052-close-recognize-expense-independently-01: operation-control

Independently verify stated outcome with the documented clean fixture and establish absence of forbidden effects.

### B052-close-recognize-expense-independently-02: concurrent-capacity

Consume part of the precise eligible slice on a competing qualified operation. Refuse stale use or prove exact remaining quantity without overwriting the committed effect.

### B052-close-recognize-expense-independently-03: stage-proof-substitution

Provide a neighboring stage receipt instead of the required owner evidence. A draft, pick, label, dispatch, delivery, invoice or posting cannot substitute for another exact qualified stage.

### B052-close-recognize-expense-independently-04: partial-versus-strict

Separate full-only and approved partial cases by changing effective policy or eligibility. Keep original demand and exact outstanding/held/cancelled assignment independently visible.

### B052-close-recognize-expense-independently-05: stale-auth-or-scope

Revoke or vary the decisive site, device assignment, expected version or actor role before the effect; no borrowing eligibility from old proof or other Book.

### B052-close-recognize-expense-independently-06: unknown-after-interruption

Interrupt before publication and separately after possible durable effect but before response. Resolve original identity; never fresh ID or duplicate quantity.

### B052-close-recognize-expense-independently-07: price-and-unit-source

Change current price or pack while retaining admitted original revision; refuse incompatible values and do not silently reprice/dimensionally convert accepted slices.

### B052-close-recognize-expense-independently-08: historical-cut-and-restore

Evaluate before and after the decisive fact and in isolated readback of old covered cut. Historical measures stay frozen and no new dispatch, charge or external notification occurs.

### B052-close-recognize-expense-independently-09: legacy-and-forbidden-effects

Exercise the compatible legacy baseline and independently check required owner state; legacy labels are not proof of new execution, cash or ledger effects.
