# Assurance Reporting Boundary

Batch 016. Repository Benwellonedge28/Vimbai, pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. First 2400 characters of each design inspected; proposed boundaries, not certified APIs.

## Reporting
Source: `rust/crates/domains/reporting/REPORTING-DESIGN.md`, blob `efde09e0571f5445bb897e3acf3d693efba38ab9`.

- Domain authority: Report composition and publication.
- Accounting authority: Financial statement definitions and disclosures.
- Acceptance: Versioned statement snapshot and completeness evidence; presentation cannot change recognised totals.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Audit
Source: `rust/crates/domains/audit/AUDIT-DESIGN.md`, blob `9ae69aa18658967722a0dfab3dba1777e77bd3a4`.

- Domain authority: Independent assurance.
- Accounting authority: Accounting decision evidence.
- Acceptance: Read-only scoped evidence; auditor findings do not mutate journals; historical misplaced-design warning requires verification.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Analytics
Source: `rust/crates/domains/analytics/ANALYTICS-DESIGN.md`, blob `1744e8c92d8f0c86248716963080424a81ccaed3`.

- Domain authority: Performance interpretation.
- Accounting authority: Recognised financial results.
- Acceptance: Separate forecasts from committed facts; preserve snapshot and policy versions.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Compliance
Source: `rust/crates/domains/compliance/COMPLIANCE-DESIGN.md`, blob `8d02060bea226c5938bbefd021d81c1bbda13c3d`.

- Domain authority: Obligation monitoring.
- Accounting authority: Accounting conformance.
- Acceptance: Proposed boundary pending full document review; unresolved requirements produce explicit review status.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Shared contract
Use canonical Common economic events, versioned evidence and explicit accounting context. No consumer-specific dispatch, reverse dependency, duplicate ledger, mathematical engine or operational register. Missing dependencies block implementation. No Common or Calculations Rust inspected. No repository writes.
