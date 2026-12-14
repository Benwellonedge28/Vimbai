# Revision 115 — Advisory continuation

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`.
Context: `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`.

## Evidence and continuation

| File | Blob | Requested offset | Next offset | Total characters |
|---|---|---:|---:|---:|
| audit.rs | 8364e0472195716af85d98aa84aa1b0e763818f7 | 14437 | EOF | 17457 |
| lib.rs | 6192ece76391ebc782a0b61367f5e98a0a8517bd | 14437 | EOF | 16727 |
| portfolios.rs | e6e592f532f631a68beda82e4fb7b395f3fa4a36 | 14437 | EOF | 15539 |
| studies.rs | 5821f72150445daa70784d4ab2c2343f8e651837 | 14437 | 18437 | 26520 |

Six of seven files retrieved through EOF, including contracts, substantive_testing and treasury from earlier batches. Studies remains partial. Offsets are provider continuation markers, not independently verified byte counts.

## Findings and acceptance gates

- Transfer pricing fixture: adjustments +10 and -10 yield gross absolute 20 and signed net 0. Preserve both metrics, currency and sign conventions; Taxation owns statutory interpretation. Gross is not itself an error when explicitly labelled.
- Analytical procedures fixture labels expenses/revenue 250/1000 = 25% as operating margin. If operating profit is gross profit less those expenses, (400-250)/1000 = 15%. Require explicit metric definition and supplied evidence; Common Financial Mathematics owns generic ratios, Audit owns judgement.
- Control fixtures explicitly accept zero tested controls as effective and one minor deficiency as ineffective individually but effective overall. Preserve counts; Audit owns aggregation policy and evidence sufficiency. Empty population cannot establish effectiveness; minor deficiency does not automatically establish overall ineffectiveness either.
- Repricing fixture includes assets 100 in unknown bucket 7-9m and 50 in 2-5y; total 150 but bucket sum 50. Treasury FX candidate must reconcile all exposures exactly once or reject unsupported bucket; no silent omission. Sum of gaps equals total assets minus total liabilities for same scope/currency. Reject overlaps and missing assignment; supplied ordering and boundary semantics.
- Profitability index fixture ranks projects but does not solve constrained portfolio optimisation. Financial Mathematics owns discounting and PI; Statistics generic optimisation; Finance/Investment owns decision constraints. Ranking alone is not optimality proof.
- Share options fixture uses gross 1000 options as dilutive effect. Preserve count separately from incremental diluted shares; applicable method and eligibility supplied by Accounting. Under illustrative treasury-stock assumptions only, 1000 options at exercise 50 and average market 60 yield 166.666... incremental shares before applicable rounding and other adjustments. Do not infer statutory EPS treatment from spot price alone.

## Migration safeguards

Preserve historical parity fixtures separately from corrected numerical contracts. No deletion, dependency change or replacement API claim. OVL-059,065,069,073,075,116,149,210 remain open. Common, Domains and Ledger Core unchanged. No Rust tests executed. Next retrieve studies.rs from 18437, then complete Advisory source evidence and consumer/API verification.
