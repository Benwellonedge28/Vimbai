# Source reconciliation — batch 006

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2,000 characters of each listed source, including module documentation. Findings are preliminary; full bodies, tests and upstream contracts remain to be inspected.

## `payroll.rs`

Evidence: Stated run, no rate computation; one deductions account.

Required design: Consume payroll facts and policy mappings; preserve deduction breakdown.

Acceptance: Posting reconciles to run; no rate recomputation.

Status: preliminary; implementation and upstream verification pending.

## `company_accounting.rs`

Evidence: Shared shareholder rows; flat 10% withholding; floating ratios.

Required design: Verify ownership and tax contracts; retain accounting equity treatment; use authoritative rates and precision.

Acceptance: Different authorized rates work; no duplicate shareholder record.

Status: preliminary; implementation and upstream verification pending.

## `departments.rs`

Evidence: Included departments ignored; headcount basis equal share.

Required design: Consume costing and workforce facts; no invented inputs; preserve accounting allocation result.

Acceptance: Actual headcount weights and inclusion rules respected.

Status: preliminary; implementation and upstream verification pending.

## `standards.rs`

Evidence: 14-standard catalogue; missing validation defaults pass; history replaced.

Required design: Verify common/regulatory catalogue authority; unknown evidence indeterminate; preserve versioned history.

Acceptance: Missing evidence never passes; old assessment reproducible.

Status: preliminary; implementation and upstream verification pending.

## `ifrs_reports.rs`

Evidence: Five fixed kinds; report data accepted as payload.

Required design: Extensible statement semantics and provenance; reporting owns rendering.

Acceptance: New statement definition works; unsupported evidence flagged.

Status: preliminary; implementation and upstream verification pending.

