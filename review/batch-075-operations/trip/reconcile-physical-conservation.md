# Reconcile physical conservation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-075-PARTIAL-TRANSPORT-DELIVERY-HANDOFF.md) · [Source trace](../../BATCH-075-SOURCE-TRACE.md).

**Scope and design owners:** [TRANSPORT_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/domains/TRANSPORT_INTEGRATION.md) · [LOGISTICS_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/domains/LOGISTICS_INTEGRATION.md) · [TRANSPORT_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/TRANSPORT_DOCUMENTS.md)

**Typed input / prestate:** Manifest10, Accepted7, Returned3, Pending0

**Decision / exact output:** Ten accounted for at cut

**Qualification and no-effect condition:** Do not double-count return transit and receipt

**Legacy compatibility:** Intermediate cuts retained

## Acceptance cases

### B075-trip-reconcile-physical-conservation-01: control

Run the typed fixture and independently verify movement, acceptance, eligible billing and exact role-specific scopes.

### B075-trip-reconcile-physical-conservation-02: scope

Swap Book, party, carrier cohort, route stop, goods slice, unit or dispatch cut while preserving visible amounts. Refuse wrong scope.

### B075-trip-reconcile-physical-conservation-03: weak-proof

Use carrier arrived label, location hint, proof attachment without eligible approver, invoice DTO or bank callback instead of required proof.

### B075-trip-reconcile-physical-conservation-04: boundary

Test missing versus zero, over-acceptance, partial slice, one-cent mismatch, invalid unit or cut as applicable. Do not clip, bill or infer lost stock.

### B075-trip-reconcile-physical-conservation-05: replay

Repeat original identity and digest then change digest. No duplication of movements, acceptance, returns or draft invoice.

### B075-trip-reconcile-physical-conservation-06: interleaving

Race return and acceptance or agreement changes at the same slice; qualify durable ordering and preserve prior cuts.

### B075-trip-reconcile-physical-conservation-07: interruption

Interrupt before/after possible commit and resolve the original scoped identity. Unknown does not permit rerouting or new effect.

### B075-trip-reconcile-physical-conservation-08: legacy

Retain pinned invoice, document and evidence behaviors; do not treat transport or delivery labels as more authoritative than their source.

### B075-trip-reconcile-physical-conservation-09: owner-isolation

Verify no payment, Ledger effect, title transfer, write-off, claims or extra billing from observation alone.
