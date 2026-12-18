# Second posted application

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-092-HUSTLE-TRADE-CREDIT-HANDOFF.md) · [Source trace](../../BATCH-092-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** A1 O2 Inbound2500 DistinctApproval P2Receipt

**Decision / exact output:** Close exactly to zero after independently verified receipt

**Qualification and no-effect condition:** Observation-only after P1 leaves25

**Legacy compatibility:** Maintain cleared bank imports and invoice record-payment compatibility without interpreting them as journal postings.

## Acceptance cases

### B092-apply-second-posted-application-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B092-apply-second-posted-application-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B092-apply-second-posted-application-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B092-apply-second-posted-application-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B092-apply-second-posted-application-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B092-apply-second-posted-application-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B092-apply-second-posted-application-07: exact-replay

Repeat identical identity and digest; no new effect.

### B092-apply-second-posted-application-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B092-apply-second-posted-application-09: interleaving

Race competing payment application, independent correction or period closure; prove exactly one eligible mutation or a stable read.

### B092-apply-second-posted-application-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B092-apply-second-posted-application-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B092-apply-second-posted-application-12: owner-isolation

Assert zero outbound collection or transfer; only separately qualified journals can change posted balances.
