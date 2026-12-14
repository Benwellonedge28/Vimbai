# Environmental domain boundary — revision 47

Source: `rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`; complete continuation retrieval 135073 characters, selected ownership passages reviewed. No Rust implementation equivalence established.

Evidence: the design states that CO₂-equivalent calculations require a specified global warming potential methodology, not ordinary unit conversion. It assigns discounting to Financial Mathematics, uncertainty to Actuarial or Statistics, measurement coordination to Valuation and recognition to Accounting. It identifies `reporting/src/esg.rs` and `ifrs/src/provisions.rs` for reconciliation.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Emissions activity × factor | Retain specialised pure composition only if unique; Environmental selects factors | Reject incompatible units and absent factors; preserve explicit factor version and methodology |
| CO₂ equivalent | Candidate specialised composition; no embedded GWP tables | Explicit gas-specific GWP and horizon; distinguish missing from zero; sum only compatible boundaries |
| Water balance | Environmental owns boundary; generic arithmetic delegates | Inflow minus outflow minus storage change reconciles; signed residual retained |
| Resource intensity | Delegate generic ratios to Financial Mathematics | Zero denominator undefined; comparable units and periods required |
| Biodiversity | Statistics owns generic diversity algorithms | Explicit population and weighting; empty population not fabricated |
| Restoration obligations | Valuation, Actuarial, Statistics and Financial Mathematics | Explicit timing, probabilities and discount basis; no recognition decision |
| ESG aggregation | Reporting owns composition; pure unique mathematics only | Prevent double counting; deterministic reduction; distinguish gross emissions and offsets |
| Biological assets | Valuation measures; Assets administers; Accounting recognises | No duplicate fair-value model; exact Money boundary and explicit uncertainty |

Migration gates: inventory consumers of ESG and provisions modules, prove numerical and semantic equivalence, preserve interfaces until approved migration, and block delegation if canonical API is absent. No local fallback engine. OVL-080, OVL-116, OVL-152 and OVL-210 remain open; no finding closed. No changes to Common, Domains or Ledger Core. Test offline identical-input reproducibility, incompatible units, absent factors, zero denominator, signed corrections, partition equivalence and rounding residual conservation. Streaming uses explicit numerical state, not storage or scheduling.
