# Apply component split

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Parent1000/700, qualifying component400/280 and retained600/420

**Decision / exact output:** Component carrying120; retained carrying180

**Qualification and no-effect condition:** Explicit components must not overlap or exceed reserves

**Legacy compatibility:** Original parent snapshot intact

## Acceptance cases

### B059-bridge-apply-component-split-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-bridge-apply-component-split-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-bridge-apply-component-split-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-bridge-apply-component-split-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-bridge-apply-component-split-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-bridge-apply-component-split-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-bridge-apply-component-split-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-bridge-apply-component-split-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-bridge-apply-component-split-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
