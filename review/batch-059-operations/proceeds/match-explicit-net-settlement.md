# Match explicit net settlement

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** Gross USD380, qualified fee USD10, independent net credit USD370, component roster

**Decision / exact output:** Net cash observation and gross/fee attribution candidates

**Qualification and no-effect condition:** Only approved scoped components can explain difference; no extra USD10 cash movement

**Legacy compatibility:** Legacy feed keeps net credit

## Acceptance cases

### B059-proceeds-match-explicit-net-settlement-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-proceeds-match-explicit-net-settlement-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-proceeds-match-explicit-net-settlement-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-proceeds-match-explicit-net-settlement-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-proceeds-match-explicit-net-settlement-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-proceeds-match-explicit-net-settlement-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-proceeds-match-explicit-net-settlement-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-proceeds-match-explicit-net-settlement-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-proceeds-match-explicit-net-settlement-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
