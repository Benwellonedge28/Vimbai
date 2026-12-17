# Conserve physical partition

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-075-PARTIAL-TRANSPORT-DELIVERY-HANDOFF.md) · [Source trace](../../BATCH-075-SOURCE-TRACE.md).

**Scope and design owners:** [TRANSPORT_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/TRANSPORT_INTEGRATION.md) · [dispatch-model.md](../../../rust/crates/domains/inventory/docs/architecture/dispatch-model.md) · [CHAIN-OF-CUSTODY.md](../../../rust/crates/domains/audit/docs/CHAIN-OF-CUSTODY.md)

**Typed input / prestate:** Manifest10, Accepted7, Returned3, Transit0

**Decision / exact output:** Exactly ten accounted once

**Qualification and no-effect condition:** No sums of cumulative and current states

**Legacy compatibility:** Keep intermediate cuts

## Acceptance cases

### B075-stock-conserve-physical-partition-01: control

Run the typed fixture and independently verify movement, acceptance, eligible billing and exact role-specific scopes.

### B075-stock-conserve-physical-partition-02: scope

Swap Book, party, carrier cohort, route stop, goods slice, unit or dispatch cut while preserving visible amounts. Refuse wrong scope.

### B075-stock-conserve-physical-partition-03: weak-proof

Use carrier arrived label, location hint, proof attachment without eligible approver, invoice DTO or bank callback instead of required proof.

### B075-stock-conserve-physical-partition-04: boundary

Test missing versus zero, over-acceptance, partial slice, one-cent mismatch, invalid unit or cut as applicable. Do not clip, bill or infer lost stock.

### B075-stock-conserve-physical-partition-05: replay

Repeat original identity and digest then change digest. No duplication of movements, acceptance, returns or draft invoice.

### B075-stock-conserve-physical-partition-06: interleaving

Race return and acceptance or agreement changes at the same slice; qualify durable ordering and preserve prior cuts.

### B075-stock-conserve-physical-partition-07: interruption

Interrupt before/after possible commit and resolve the original scoped identity. Unknown does not permit rerouting or new effect.

### B075-stock-conserve-physical-partition-08: legacy

Retain pinned invoice, document and evidence behaviors; do not treat transport or delivery labels as more authoritative than their source.

### B075-stock-conserve-physical-partition-09: owner-isolation

Verify no payment, Ledger effect, title transfer, write-off, claims or extra billing from observation alone.
