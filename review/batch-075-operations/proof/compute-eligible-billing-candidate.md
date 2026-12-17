# Compute eligible billing candidate

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-075-PARTIAL-TRANSPORT-DELIVERY-HANDOFF.md) · [Source trace](../../BATCH-075-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [LOGISTICS_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/LOGISTICS_DOCUMENTS.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)

**Typed input / prestate:** QualifiedAccepted7, USD2/unit, ContractRev

**Decision / exact output:** USD14 candidate only

**Qualification and no-effect condition:** Unresolved or returned units excluded

**Legacy compatibility:** Original ten dispatched visible

## Acceptance cases

### B075-proof-compute-eligible-billing-candidate-01: control

Run the typed fixture and independently verify movement, acceptance, eligible billing and exact role-specific scopes.

### B075-proof-compute-eligible-billing-candidate-02: scope

Swap Book, party, carrier cohort, route stop, goods slice, unit or dispatch cut while preserving visible amounts. Refuse wrong scope.

### B075-proof-compute-eligible-billing-candidate-03: weak-proof

Use carrier arrived label, location hint, proof attachment without eligible approver, invoice DTO or bank callback instead of required proof.

### B075-proof-compute-eligible-billing-candidate-04: boundary

Test missing versus zero, over-acceptance, partial slice, one-cent mismatch, invalid unit or cut as applicable. Do not clip, bill or infer lost stock.

### B075-proof-compute-eligible-billing-candidate-05: replay

Repeat original identity and digest then change digest. No duplication of movements, acceptance, returns or draft invoice.

### B075-proof-compute-eligible-billing-candidate-06: interleaving

Race return and acceptance or agreement changes at the same slice; qualify durable ordering and preserve prior cuts.

### B075-proof-compute-eligible-billing-candidate-07: interruption

Interrupt before/after possible commit and resolve the original scoped identity. Unknown does not permit rerouting or new effect.

### B075-proof-compute-eligible-billing-candidate-08: legacy

Retain pinned invoice, document and evidence behaviors; do not treat transport or delivery labels as more authoritative than their source.

### B075-proof-compute-eligible-billing-candidate-09: owner-isolation

Verify no payment, Ledger effect, title transfer, write-off, claims or extra billing from observation alone.
