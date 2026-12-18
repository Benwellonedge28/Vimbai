# Current scope authorization

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-085-OFFLINE-HUSTLE-HANDOFF.md) · [Source trace](../../BATCH-085-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md)

**Typed input / prestate:** OriginalBook Principal DeviceGeneration CurrentGrant

**Decision / exact output:** Reauthorize at dispatch against original scope

**Qualification and no-effect condition:** Revoked grant remains locally restricted; send no payload

**Legacy compatibility:** Keep existing scheduler and signed journal delivery separate. No mounted inert sale endpoint is claimed.

## Acceptance cases

### B085-sync-current-scope-authorization-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B085-sync-current-scope-authorization-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B085-sync-current-scope-authorization-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B085-sync-current-scope-authorization-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B085-sync-current-scope-authorization-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B085-sync-current-scope-authorization-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B085-sync-current-scope-authorization-07: exact-replay

Repeat identical identity and digest; no new effect.

### B085-sync-current-scope-authorization-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B085-sync-current-scope-authorization-09: interleaving

Race a duplicate tap, Book switch, authz revocation or reconnect; prove exactly one eligible mutation or a stable read.

### B085-sync-current-scope-authorization-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B085-sync-current-scope-authorization-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B085-sync-current-scope-authorization-12: owner-isolation

Assert no stock decrement, funds movement, official receipt or ledger mutation from this pilot.
