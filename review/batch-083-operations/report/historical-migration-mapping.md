# Historical migration mapping

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-083-PREVENTIVE-MAINTENANCE-HANDOFF.md) · [Source trace](../../BATCH-083-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** LegacyAssetId MeterId OrderId UniqueMap

**Decision / exact output:** Preserve byte digest and original IDs through one-to-one mappings

**Qualification and no-effect condition:** Collision or unresolved scope quarantines cutover

**Legacy compatibility:** Leave legacy responses and maintenance designs intact; new reports cannot repurpose status as evidence.

## Acceptance cases

### B083-report-historical-migration-mapping-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B083-report-historical-migration-mapping-02: scope

Change the Book, asset, cycle or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B083-report-historical-migration-mapping-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B083-report-historical-migration-mapping-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B083-report-historical-migration-mapping-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B083-report-historical-migration-mapping-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B083-report-historical-migration-mapping-07: exact-replay

Repeat identical identity and digest; no new effect.

### B083-report-historical-migration-mapping-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B083-report-historical-migration-mapping-09: interleaving

Race a meter correction, policy revision or competing work-order request; prove exactly one eligible mutation or a stable read.

### B083-report-historical-migration-mapping-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B083-report-historical-migration-mapping-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B083-report-historical-migration-mapping-12: owner-isolation

Assert no equipment activation, stock movement, funds transfer or ledger mutation from this workflow.
