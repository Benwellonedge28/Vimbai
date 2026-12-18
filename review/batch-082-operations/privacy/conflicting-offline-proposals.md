# Conflicting offline proposals

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [HOUSEHOLD_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/organisational/HOUSEHOLD_DOCUMENTS.md)

**Typed input / prestate:** BaseRev CurrentHead LocalProposal ActorGrant

**Decision / exact output:** Keep conflict as explicit fork with no financial effects

**Qualification and no-effect condition:** Never last-writer-wins a consented split

**Legacy compatibility:** Preserve archived Household contracts, ciphertext boundaries and prior offline paths. New override approval never derives from transport.

## Acceptance cases

### B082-privacy-conflicting-offline-proposals-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-privacy-conflicting-offline-proposals-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-privacy-conflicting-offline-proposals-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-privacy-conflicting-offline-proposals-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-privacy-conflicting-offline-proposals-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-privacy-conflicting-offline-proposals-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-privacy-conflicting-offline-proposals-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-privacy-conflicting-offline-proposals-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-privacy-conflicting-offline-proposals-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-privacy-conflicting-offline-proposals-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-privacy-conflicting-offline-proposals-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-privacy-conflicting-offline-proposals-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
