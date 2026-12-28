# Negotiate partial-delivery capability

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-075-PARTIAL-TRANSPORT-DELIVERY-HANDOFF.md) · [Source trace](../../BATCH-075-SOURCE-TRACE.md).

**Scope and design owners:** [TRANSPORT.md](../../../rust/crates/platform/offline-sync/docs/TRANSPORT.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** ClientVersion, BookScope, OwnerCapabilities

**Decision / exact output:** Versioned typed support or Unsupported

**Qualification and no-effect condition:** Do not fall through to legacy completion route

**Legacy compatibility:** Legacy clients retain their read shape

## Acceptance cases

### B075-qual-negotiate-partial-delivery-capability-01: control

Run the typed fixture and independently verify movement, acceptance, eligible billing and exact role-specific scopes.

### B075-qual-negotiate-partial-delivery-capability-02: scope

Swap Book, party, carrier cohort, route stop, goods slice, unit or dispatch cut while preserving visible amounts. Refuse wrong scope.

### B075-qual-negotiate-partial-delivery-capability-03: weak-proof

Use carrier arrived label, location hint, proof attachment without eligible approver, invoice DTO or bank callback instead of required proof.

### B075-qual-negotiate-partial-delivery-capability-04: boundary

Test missing versus zero, over-acceptance, partial slice, one-cent mismatch, invalid unit or cut as applicable. Do not clip, bill or infer lost stock.

### B075-qual-negotiate-partial-delivery-capability-05: replay

Repeat original identity and digest then change digest. No duplication of movements, acceptance, returns or draft invoice.

### B075-qual-negotiate-partial-delivery-capability-06: interleaving

Race return and acceptance or agreement changes at the same slice; qualify durable ordering and preserve prior cuts.

### B075-qual-negotiate-partial-delivery-capability-07: interruption

Interrupt before/after possible commit and resolve the original scoped identity. Unknown does not permit rerouting or new effect.

### B075-qual-negotiate-partial-delivery-capability-08: legacy

Retain pinned invoice, document and evidence behaviors; do not treat transport or delivery labels as more authoritative than their source.

### B075-qual-negotiate-partial-delivery-capability-09: owner-isolation

Verify no payment, Ledger effect, title transfer, write-off, claims or extra billing from observation alone.
