# Proof tier differentiation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-085-OFFLINE-HUSTLE-HANDOFF.md) · [Source trace](../../BATCH-085-SOURCE-TRACE.md).

**Scope and design owners:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md)

**Typed input / prestate:** TestId ArtifactDigest Runner ActualOwnerEvidence

**Decision / exact output:** Record mocked, device and backend cases separately as NotRun/Blocked/Failed/Pass

**Qualification and no-effect condition:** Cannot certify end-to-end with HTTP mocks or skipped cases

**Legacy compatibility:** Current legacy Book creation and journal tests remain in scope; new restart test must exercise a separate admitted Book.

## Acceptance cases

### B085-ci-proof-tier-differentiation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B085-ci-proof-tier-differentiation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B085-ci-proof-tier-differentiation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B085-ci-proof-tier-differentiation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B085-ci-proof-tier-differentiation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B085-ci-proof-tier-differentiation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B085-ci-proof-tier-differentiation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B085-ci-proof-tier-differentiation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B085-ci-proof-tier-differentiation-09: interleaving

Race a duplicate tap, Book switch, authz revocation or reconnect; prove exactly one eligible mutation or a stable read.

### B085-ci-proof-tier-differentiation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B085-ci-proof-tier-differentiation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B085-ci-proof-tier-differentiation-12: owner-isolation

Assert no stock decrement, funds movement, official receipt or ledger mutation from this pilot.
