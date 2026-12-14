# Source reconciliation 124 — resumed multi-package batch

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Context: `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Seven files retrieved to EOF; selected implementation lines examined, not exhaustive semantic review. Previous 30-file attempt did not return a completed result. No cause established. Group Accounting 3/11, IFRS 2/9, Reporting 2/10; cumulative 85/179. Remaining in this group: 23. No finding closed, no Rust tests or repository changes. All existing interfaces protected until verified migration. Common and Domains unchanged.

## group_accounting
- business_combination.rs (3aa912560b16a08a4c0e9a43e15f846f49c08ab7): numeric JSON defaults zero; goodwill recognition defaults true. Accounting owns recognition; require explicit evidence and preserve exact consideration/net asset arithmetic.
- impairment.rs (d88f24ebd5f0d93e52f84c6e4e341dcbd8c4fc76): CGU and recoverable amount interface identified; reconcile measurement with Valuation and recognition/allocation with Accounting; no claim of formula equivalence yet.
- pension.rs (b03543be8342abcd634ebbce9022edd702a20291): zero actual return triggers fallback, as in equity_payroll/pension.rs. Distinguish absent from zero; preserve roll-forward until canonical Actuarial/Pensions/Accounting interfaces verified.

## ifrs
- provisions.rs (140f822d28e5d63cfabd14fa4b9180ca62b10f48): missing numeric fields default zero, boolean defaults true. Require explicit recognition evidence; Accounting owns decisions, Common supplies pure measurement operations.
- segments.rs (cc6160b0b0c092810d3e26cfb75b457c64f3bb1f): zero-total branch identified; verify undefined ratio handling, complete population and segment methodology before migration.

## reporting
- xbrl.rs (999902d9ac57aa4c7c71e5481e79cda48c35aea4): absent/invalid fact values default zero; taxonomy defaults ifrs-full and decimals defaults zero. Reporting owns taxonomy, contexts, units and document construction; preserve exact values and explicit absence.
- financial.rs (06d199b1f326636070c662c1061adffec225782b): local ratios and ROE threshold 10. Delegate generic ratios to Financial Mathematics; interpretation belongs to Analytics/Reporting; validate missing and zero denominators.

## Proposed acceptance fixtures (not executed)
- Consideration 120 and net identifiable assets 100: arithmetic residual 20 in a simplified full acquisition; recognition requires supplied accounting methodology and evidence.
- Carrying amount 100, recoverable amount 80: measurement shortfall 20; allocation and recognition separate.
- Actual pension return explicitly zero remains zero, even if expected return is 5.
- Missing provision evidence cannot imply recognition; zero amount is distinct from missing amount.
- Segment ratio with denominator zero is undefined.
- Missing XBRL fact is absent, not zero; explicit zero remains zero.
- Profit 10, equity 100 gives ROE 10%; equity zero gives undefined, not zero. No universal recommendation threshold.

## Gates
Canonical API and consumer verification, independent exact arithmetic tests, full source review and explicit retirement approval remain required. OVL-018,059,069,071,072,074,116,148,152,210 remain open.
