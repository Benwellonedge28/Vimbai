# Cash versus outside evidence

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md)

**Typed input / prestate:** FundingAccount RefScope HouseholdPerimeter

**Decision / exact output:** Personal accounts remain outside Household cash views

**Qualification and no-effect condition:** Do not copy private movement into Book cash

**Legacy compatibility:** Keep Documents and Banking sources separate. This design does not promote optional personal evidence to a Household cash event.

## Acceptance cases

### B082-evidence-cash-versus-outside-evidence-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-evidence-cash-versus-outside-evidence-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-evidence-cash-versus-outside-evidence-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-evidence-cash-versus-outside-evidence-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-evidence-cash-versus-outside-evidence-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-evidence-cash-versus-outside-evidence-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-evidence-cash-versus-outside-evidence-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-evidence-cash-versus-outside-evidence-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-evidence-cash-versus-outside-evidence-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-evidence-cash-versus-outside-evidence-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-evidence-cash-versus-outside-evidence-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-evidence-cash-versus-outside-evidence-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
