# Direction qualification

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md)

**Typed input / prestate:** O1 PayerParty PayeeParty Direction Proof

**Decision / exact output:** Qualify B to A payment only once under same owner record

**Qualification and no-effect condition:** Reversed direction or ambiguous payee stays unresolved

**Legacy compatibility:** Keep Documents and Banking sources separate. This design does not promote optional personal evidence to a Household cash event.

## Acceptance cases

### B082-evidence-direction-qualification-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-evidence-direction-qualification-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-evidence-direction-qualification-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-evidence-direction-qualification-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-evidence-direction-qualification-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-evidence-direction-qualification-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-evidence-direction-qualification-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-evidence-direction-qualification-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-evidence-direction-qualification-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-evidence-direction-qualification-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-evidence-direction-qualification-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-evidence-direction-qualification-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
