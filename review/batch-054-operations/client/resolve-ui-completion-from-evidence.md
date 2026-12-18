# Resolve UI completion from evidence

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-054-SPLIT-TENDER-HANDOFF.md) · [Source trace](../../BATCH-054-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Sale, cash, mobile, batch, bank and journal owner states

**Decision / exact output:** Independent status vector and scoped proofs

**Qualification and no-effect condition:** Generic HTTP success, pending transport or labels cannot qualify another stage

**Legacy compatibility:** Legacy response shape separately identified

## Acceptance cases

### B054-client-resolve-ui-completion-from-evidence-01: operation-control

Perform the exact admitted or refused fixture and inspect owner output and prohibited effects independently.

### B054-client-resolve-ui-completion-from-evidence-02: tender-role-substitution

Substitute equal-looking drawer, mobile, net batch, bank or posting evidence for the decisive stage. Do not promote the target state.

### B054-client-resolve-ui-completion-from-evidence-03: unexplained-component

Keep gross and net but omit the decisive exact itemized fee, adjustment, change or disposition. Retain open variance or incomplete proof; do not invent values.

### B054-client-resolve-ui-completion-from-evidence-04: duplicate-or-ambiguous

Present the same scoped source through another transport or a different same-amount source. Deduplicate only the former when qualified; do not consume capacity twice or choose ambiguous match.

### B054-client-resolve-ui-completion-from-evidence-05: scope-currency

Use different eligible-looking merchant, Book, account, tender direction or currency. Verify independent scope and no default FX or wrong-role mutation.

### B054-client-resolve-ui-completion-from-evidence-06: retry-original

Interrupt before owner commitment and separately after possible commitment but before reply. Resolve original ID/digest; no retry command to provider or automatic new tender.

### B054-client-resolve-ui-completion-from-evidence-07: effective-and-known-cut

Move the decisive receipt, batch or bank observation after the historical cut or admit a later linked qualifying correction. Preserve both cuts and never backdate based only on status.

### B054-client-resolve-ui-completion-from-evidence-08: independent-net-readback

Withhold actual bank or Ledger witness while keeping close arithmetic and provider confirmation. Expected net or observed capture remains distinct from landed funds and durable posting.

### B054-client-resolve-ui-completion-from-evidence-09: compatibility-and-negative-effects

Check pinned response compatibility and provider readback in an isolated fixture. Assert no duplicate sale, cash credit, provider transfer, payout, refund or unrelated owner state change.
