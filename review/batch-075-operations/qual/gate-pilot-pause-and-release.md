# Gate pilot pause and release

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-075-PARTIAL-TRANSPORT-DELIVERY-HANDOFF.md) · [Source trace](../../BATCH-075-SOURCE-TRACE.md).

**Scope and design owners:** [TRANSPORT.md](../../../rust/crates/platform/offline-sync/docs/TRANSPORT.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** CapabilityFence, BuildDigest, ExactStageEvidence

**Decision / exact output:** Pause new writes; Pass only with observed qualification

**Qualification and no-effect condition:** Skipped stage remains NotRun; no legacy bypass

**Legacy compatibility:** Authorized reads and original lookups survive

## Acceptance cases

### B075-qual-gate-pilot-pause-and-release-01: control

Run the typed fixture and independently verify movement, acceptance, eligible billing and exact role-specific scopes.

### B075-qual-gate-pilot-pause-and-release-02: scope

Swap Book, party, carrier cohort, route stop, goods slice, unit or dispatch cut while preserving visible amounts. Refuse wrong scope.

### B075-qual-gate-pilot-pause-and-release-03: weak-proof

Use carrier arrived label, location hint, proof attachment without eligible approver, invoice DTO or bank callback instead of required proof.

### B075-qual-gate-pilot-pause-and-release-04: boundary

Test missing versus zero, over-acceptance, partial slice, one-cent mismatch, invalid unit or cut as applicable. Do not clip, bill or infer lost stock.

### B075-qual-gate-pilot-pause-and-release-05: replay

Repeat original identity and digest then change digest. No duplication of movements, acceptance, returns or draft invoice.

### B075-qual-gate-pilot-pause-and-release-06: interleaving

Race return and acceptance or agreement changes at the same slice; qualify durable ordering and preserve prior cuts.

### B075-qual-gate-pilot-pause-and-release-07: interruption

Interrupt before/after possible commit and resolve the original scoped identity. Unknown does not permit rerouting or new effect.

### B075-qual-gate-pilot-pause-and-release-08: legacy

Retain pinned invoice, document and evidence behaviors; do not treat transport or delivery labels as more authoritative than their source.

### B075-qual-gate-pilot-pause-and-release-09: owner-isolation

Verify no payment, Ledger effect, title transfer, write-off, claims or extra billing from observation alone.
