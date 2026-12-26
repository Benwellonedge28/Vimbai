# Common specialist freeze review 03 — Batch 246

Status: preliminary design review; not final freeze or implementation admission. Retained archive evidence only. Original specialist designs remain to be recovered and compared.

## Proposed dispositions

- Common root owns generic exact arithmetic and solvers; Financial Mathematics owns financial equations and conventions, not duplicate numerical algorithms. Require signed dated cash flows, explicit rate and calendar conventions, zero-rate limits, validated knots, explicit extrapolation, certified root intervals and search coverage. No root differs from incomplete search. Preserve FC-310–325.
- Financial Instruments owns immutable term revisions and payoff candidates, not holdings, settlement execution or accounting classification. Ticker is alias; missing fixing or trigger remains unresolved; currency and dimension compatibility required. Partial settlement is not finality. Payoff before expiry is not a valuation.
- Valuation owns reusable measurement semantics and evidence; market, cost and income approaches use supplied evidence. Delegate discounting and probability primitives. Distinguish numerical, input and model uncertainty; interval spanning multiple quantization outcomes is unresolved. No automatic recognition or invented quote.
- Actuarial owns contingent projections, validated mortality and transition assumptions, expected benefits and survival semantics; delegate discounting and generic estimation. Conserve probability mass; absorbing states remain absorbing; missing age or assumption is not zero; no implicit extrapolation. Expected benefits are not approved reserves.
- All interfaces are consumer-independent, Safe Rust, offline-capable, versioned, with explicit precision and resource contexts and typed incomplete/failure outcomes. No new Cargo edges or physical module allocations approved. Preserve existing compatibility and six-decimal journal interchange. Specialist model allocation with Calculations remains subject to approval.

## Reference acceptance obligations (not executed)

- Cash flows -100,230,-132 have roots 0.1 and 0.2; qualified search covering both must report both.
- Call at strike yields zero with valid evidence; missing fixing remains unresolved.
- Cash flow 100 with factor interval [0.79,0.81] yields [79,81], not a fabricated exact point.
- Conditional mortality 0.1 then 0.2 yields survival 0.72; benefit 100 with factor 0.9 yields 64.8. Reject invalid transition rows and missing assumptions.
- Verify cancellation, resource exhaustion, deterministic replay, incompatible units/currencies, unsupported methods and immutable editions independently.

## Freeze progress and blockers

12/16 specialist foundations preliminarily reviewed. Economic Events, Contracts, Statistics and Internationalisation remain. Full original design comparison, physical ownership, signatures, normative precedence, cross-reference verification and owner approval remain open. All seven implementation assurance gates remain open. No repository source changes or Rust tests. No canonical contract or prerequisite route amendments.

## Retained source digests

- `common/rust/crates/common/actuarial/RECONCILIATION-WORKING.md` — `e1f2363dbfb940229a9b7ddf42a8b029d9dffc3bdfd8e7a1ae08566d847da187`
- `common/rust/crates/common/financial_instruments/RECONCILIATION-WORKING.md` — `b2cfaef47f327e929dd427cf7b5a562d4277b80a446f94c350116c87740f1f97`
- `common/rust/crates/common/financial_math/RECONCILIATION-WORKING.md` — `218b0f17d48169e27b5efb7ada154f7de305db556af3962b06a7409e27886365`
- `common/rust/crates/common/specifications/actuarial/CONTINGENT-PROJECTION-CONTRACT.md` — `2e21c562923d30adc8ba2e9d2dfb6b4c066fa1503ec68a1c185976680fe0fd93`
- `common/rust/crates/common/specifications/actuarial/LIFE-CONTINGENT-MODELS.md` — `6016c5bf7c466cfc0624e39a02dd4a289e57f426bd21eb5f6154b19c6855dde4`
- `common/rust/crates/common/specifications/financial_instruments/INSTRUMENT-TERMS-AND-SETTLEMENT-CONTRACT.md` — `b4d930cf06df1529e616db789a8a027776c31afd3d18d9afa09831f4e7f1b982`
- `common/rust/crates/common/specifications/financial_instruments/PAYOFF-SEMANTICS.md` — `cc27ff778f1583a31d828592a3a86b88904e15ee72ecf39b64f32939e0064221`
- `common/rust/crates/common/specifications/financial_math/FINANCIAL-MODELS.md` — `0eb61f014d6e44e53d7f964db483aef8ab4a1ad1b9001dd43047084339865816`
- `common/rust/crates/common/specifications/financial_math/SOLVER-AND-CURVE-CONTRACT.md` — `1b6d76cc544ac7a25cf135035b40268f87d19a59ff0aa676b9284ec8d74db72c`
- `common/rust/crates/common/specifications/valuation/MEASUREMENT-MODELS.md` — `e20f71af265bd90ffb43f3a2844f9e18197eb246df5dbf7365a2f2e3c37fc18d`
- `common/rust/crates/common/specifications/valuation/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md` — `3a1d0f252f1150414cbd637194fbc513d31b812cd19d43318be35cc48f6152db`
- `common/rust/crates/common/valuation/RECONCILIATION-WORKING.md` — `3045af12fdb9f4ad6cebf72b0e0785de58545fc33758f824b92ca8327c49e57f`
