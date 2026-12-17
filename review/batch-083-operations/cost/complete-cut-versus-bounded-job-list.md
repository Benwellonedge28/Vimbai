# Complete cut versus bounded job list

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-083-PREVENTIVE-MAINTENANCE-HANDOFF.md) · [Source trace](../../BATCH-083-SOURCE-TRACE.md).

**Scope and design owners:** [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** JobRegisterPage SourceCoverageReceipt QualifiedSourceIds

**Decision / exact output:** Completeness verified independently of finite legacy result

**Qualification and no-effect condition:** Never infer sufficient coverage from bounded total

**Legacy compatibility:** Keep legacy Costing routes and bounded results. Coverage and classification for the new view must qualify independently.

## Acceptance cases

### B083-cost-complete-cut-versus-bounded-job-list-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B083-cost-complete-cut-versus-bounded-job-list-02: scope

Change the Book, asset, cycle or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B083-cost-complete-cut-versus-bounded-job-list-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B083-cost-complete-cut-versus-bounded-job-list-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B083-cost-complete-cut-versus-bounded-job-list-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B083-cost-complete-cut-versus-bounded-job-list-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B083-cost-complete-cut-versus-bounded-job-list-07: exact-replay

Repeat identical identity and digest; no new effect.

### B083-cost-complete-cut-versus-bounded-job-list-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B083-cost-complete-cut-versus-bounded-job-list-09: interleaving

Race a meter correction, policy revision or competing work-order request; prove exactly one eligible mutation or a stable read.

### B083-cost-complete-cut-versus-bounded-job-list-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B083-cost-complete-cut-versus-bounded-job-list-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B083-cost-complete-cut-versus-bounded-job-list-12: owner-isolation

Assert no equipment activation, stock movement, funds transfer or ledger mutation from this workflow.
