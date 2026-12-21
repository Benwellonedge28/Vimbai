# Ownership

This file owns source authority for Reporting.

Exact planned placement: [pinned master](../../../REPORTING-DESIGN.md) at source line 678; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 678 specifies src/sources/validation/source_authority.rs.

Required behavior: Check exact producer and approved authority at scope/cut, not caller-supplied source label.

Reconciliation rule: A report source descriptor retains externally supplied issuing-owner reference and source edition separately from any independent verification result.

# Integration

```text
authorised report request with verified owner evidence
   ↓
source authority for Reporting
   ↓
authorised reviewer, recipient or publication consumer
```

# Scalability

No semantic limit is imposed on qualified datasets, editions, query coverage or retained source revisions. Page by stable key and enforce explicit configurable budgets.

# Determinism

Freeze exact scope, versions, evidence cuts, ordering and numeric policy. Replays cannot change authorized identities or amounts.

# Resource safety

Use Safe Rust only. Page or stream bounded data, use checked accounting, release scratch on cancellation and retain verified checkpoints.

# Errors

Distinguish invalid, unauthorized, unsupported, stale, partial and unknown. Do not report an unexecuted effect or expose protected methods or data.

# Serialization

Version persisted or transferred records and bind canonical scope, cut, exact units/currencies and owner receipts. Minimize disclosure and never serialize credentials.

# Testing

Historical case `AR76-02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1665; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy source record S1 identifies issuer I1 and edition 3 with no verification result; read I1/edition 3 and result unknown.

AR76-02 (NotRun): Two snapshots combine assets at 10:00 and liabilities at 10:05. Expected: Block qualified point-in-time statement or label mixed-cut partial view; record both cuts and missing compatible source.


---



### Revision 76: Source Authority For Reporting

**Planned; NotRun.** `src/sources/validation/source_authority.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 678.

Check exact producer and approved authority at scope/cut, not caller-supplied source label.

Acceptance: AR76-02 (NotRun): Two snapshots combine assets at 10:00 and liabilities at 10:05. Expected: Block qualified point-in-time statement or label mixed-cut partial view; record both cuts and missing compatible source.
