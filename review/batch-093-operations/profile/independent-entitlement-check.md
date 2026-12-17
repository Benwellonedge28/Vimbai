# Independent entitlement check

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-093-HUSTLE-OPTIONAL-GROWTH-HANDOFF.md) · [Source trace](../../BATCH-093-SOURCE-TRACE.md).

**Scope and design owners:** [TENANCY-DESIGN.md](../../../rust/crates/platform/tenancy/TENANCY-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** RequestedFeature CurrentEntitlement PolicyEpoch

**Decision / exact output:** Activate only qualified new features, not every target profile feature

**Qualification and no-effect condition:** Unsupported feature remains off without history loss

**Legacy compatibility:** Metadata-only update and current Book creation retain their paths. No implicit ownership change.

## Acceptance cases

### B093-profile-independent-entitlement-check-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B093-profile-independent-entitlement-check-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B093-profile-independent-entitlement-check-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B093-profile-independent-entitlement-check-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B093-profile-independent-entitlement-check-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B093-profile-independent-entitlement-check-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B093-profile-independent-entitlement-check-07: exact-replay

Repeat identical identity and digest; no new effect.

### B093-profile-independent-entitlement-check-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B093-profile-independent-entitlement-check-09: interleaving

Race competing profile changes, role revocation or an unresolved pre-cut transaction; prove exactly one eligible mutation or a stable read.

### B093-profile-independent-entitlement-check-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B093-profile-independent-entitlement-check-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B093-profile-independent-entitlement-check-12: owner-isolation

Assert no filings, communications, transfers, financial entries or automatic cross-Book adoption.
