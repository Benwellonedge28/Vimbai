# Source reconciliation 132 — Performance Measures
Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Eight files retrieved to EOF; targeted inspection, not exhaustive semantic review.

| Source | Blob SHA | Required design correction |
|---|---|---|
| controls.rs | 9b8b12ca990680945fbcf30bfbac3776e6632fb8 | Audit owns deficiency classification; fixed 5% boundary is policy. Validate sample and exception counts. |
| fx.rs | 312bca9e0d0f4cda64a35d2766563a810533430f | Canonical Market Data and Financial Math; remove fixed 0.002 hedge cost; reconcile Treasury FX duplicate. |
| inventory.rs | 40d3d29c5a45b36d465ceb8affb33968815a8697 | Preserve exact Money and costing methods; reject malformed or absent cost/quantity rather than zero; explicit method and chronology. |
| profit.rs | a02aa8cd154a6cfc450ad20d49e9b8cff50207e4 | Canonical margin and aggregation; validate years and denominator; Taxation supplies tax treatment. |
| realizable.rs | dbeb1ed9ad9290453089ea6afdf46efea6dd78a1 | Common Valuation owns NRV, scrap and residual models; reject invalid money and checked year conversion. |
| scorecard.rs | 1a83ac6e95fa8fc4e3ff82cc07ee6b0dd9cf5d07 | Analytics supplies perspectives, weights and thresholds; no fixed divisor four; undefined zero weight. |
| lib.rs | aa616326dbfc8c4b42f3d4f842d501213f92231e | Preserve exports; detailed consumer review pending. |
| tests.rs | 82fca7b88f2332549a67ad10b495ecbd999680b9 | Preserve tests; detailed test review and execution pending. |

Fixtures: opening 100 x 10 plus purchase 100 x 14, sale 120: FIFO cost 1280 closing 1120; weighted average cost 1440 closing 960; both conserve 2400. Three equally weighted perspective scores 90,80,70 yield 80, not 60. Missing cost differs from zero cost. No recognition, posting or policy in Calculations. Inventory costing remains protected pending canonical API and consumer equivalence; no deletion authorised. OVL-065,066,069,073,079,080,116,210 remain open. Performance Measures 8/8; overall 143/179; 0/300 findings closed. No Rust tests or repository edits.
