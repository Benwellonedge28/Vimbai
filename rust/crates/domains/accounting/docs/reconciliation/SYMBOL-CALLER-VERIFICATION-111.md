# Symbol and caller verification protocol — 111

For each public symbol record source path, pinned blob, exact signature, reexport path, feature conditions, direct and indirect callers, target owner, adapter mapping, error semantics, fixture IDs and verification result. Discover imports, aliases, glob reexports, qualified calls, trait implementations, macros, generated bindings and external documented interfaces. Search alone cannot prove absence of callers. Compile workspace feature combinations and supported external interfaces before removal. Do not inspect Common or Calculations Rust sources; use their design contracts and build evidence when available.

## Proposed regression gates (unexecuted)

- API111-01: balance_sheet: Preserve signed balances and explicit as-of scope; reject incomplete snapshot certification. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-02: cash_flow_schedule: Separate projections from actuals; include initial investment in applicable projection totals. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-03: cashbook: Require durable receipt for posted status; pending and repeated void must not change committed balance. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-04: company_accounting: Preserve capital and distribution treatment; operational company registration stays with its authority. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-05: departments: Preserve dimensional attribution; prevent duplicate allocation and cross-period contamination. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-06: fund_accounting: Preserve restricted fund treatment and reconcile movements to authoritative ledger evidence. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-07: ifrs_reports: Preserve statement and note semantics; bind approval to exact revision. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-08: intercompany: Require reciprocal evidence, currency and perimeter; matching evidence from Ledger Services. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-09: ledger_book: Preserve queries and proof access through Ledger Services; route mutations through validated execution; no committed deletion. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-10: revenue_recognition: Preserve allocation and partial recognition; delegate reusable arithmetic; stable occurrence identity. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

- API111-11: standards: Preserve framework selection and mappings; missing compliance evidence is not pass. Verify legacy and new entry points against the same authorised fixture; intentional corrections must be recorded rather than treated as equivalence.

## Cutover

Keep legacy adapters until caller migration and tests pass. Never dual-post during shadow comparison. Compare proposed decisions and exact effects without committing the shadow path. Rollback changes routing only, never committed history. Unknown commitment requires authoritative lookup with original operation identity.

No fresh repository caller search or executable testing was performed in this batch.
