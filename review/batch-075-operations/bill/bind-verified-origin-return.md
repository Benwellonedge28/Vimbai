# Bind verified origin return

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-075-PARTIAL-TRANSPORT-DELIVERY-HANDOFF.md) · [Source trace](../../BATCH-075-SOURCE-TRACE.md).

**Scope and design owners:** [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** OriginReceiptId, Returned3, OriginalDispatchRef

**Decision / exact output:** Return completed for three

**Qualification and no-effect condition:** Confirm lineage and do not alter accepted seven

**Legacy compatibility:** Original attempts remain

## Acceptance cases

### B075-bill-bind-verified-origin-return-01: control

Run the typed fixture and independently verify movement, acceptance, eligible billing and exact role-specific scopes.

### B075-bill-bind-verified-origin-return-02: scope

Swap Book, party, carrier cohort, route stop, goods slice, unit or dispatch cut while preserving visible amounts. Refuse wrong scope.

### B075-bill-bind-verified-origin-return-03: weak-proof

Use carrier arrived label, location hint, proof attachment without eligible approver, invoice DTO or bank callback instead of required proof.

### B075-bill-bind-verified-origin-return-04: boundary

Test missing versus zero, over-acceptance, partial slice, one-cent mismatch, invalid unit or cut as applicable. Do not clip, bill or infer lost stock.

### B075-bill-bind-verified-origin-return-05: replay

Repeat original identity and digest then change digest. No duplication of movements, acceptance, returns or draft invoice.

### B075-bill-bind-verified-origin-return-06: interleaving

Race return and acceptance or agreement changes at the same slice; qualify durable ordering and preserve prior cuts.

### B075-bill-bind-verified-origin-return-07: interruption

Interrupt before/after possible commit and resolve the original scoped identity. Unknown does not permit rerouting or new effect.

### B075-bill-bind-verified-origin-return-08: legacy

Retain pinned invoice, document and evidence behaviors; do not treat transport or delivery labels as more authoritative than their source.

### B075-bill-bind-verified-origin-return-09: owner-isolation

Verify no payment, Ledger effect, title transfer, write-off, claims or extra billing from observation alone.
