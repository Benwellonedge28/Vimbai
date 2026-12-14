# Contracts domain boundary — revision 44

Source: rust/crates/domains/contracts/CONTRACTS-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 121292 characters; selected ownership passages reviewed, not implementation equivalence.

Evidence: CTR-005 assigns financial calculations to Financial Mathematics; CTR-006 assigns actuarial calculations to Actuarial. The design preserves existing lease termination calculations within current financial and asset authorities, identifies multiple settlement calculations and hardcoded trade-finance rates and risk thresholds, and prohibits another valuation, tax or financial mathematics engine.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| Interest and penalty arithmetic | Delegate Financial Mathematics; contract authority supplies applicable terms | Zero rate, negative rate where permitted, irregular dates, explicit day count; no invented default |
| Payment schedules | Calendar plus Financial Mathematics | Leap dates, stub periods, principal conservation, explicit rounding |
| Settlement compositions | Retain only unique pure formula after Finance/Risk equivalence comparison | Same inputs and conventions produce same outputs; missing rates fail explicitly; no settlement execution |
| Lease termination | Preserve current financial/asset authority; IFRS package delegates generic math | Partial termination, residual balance and rounding reconcile; no derecognition decision |
| Contingent obligations | Valuation or Actuarial according to model | Probability and scenario assumptions explicit; missing inputs not zero; uncertainty labelled |
| Covenant ratios | Financial Mathematics or unique specialised composition | Zero denominator undefined; no compliance conclusion; explicit numerator and denominator scope |
| Trade finance | Delegate generic rates and risk mathematics; retain unique composition only | No fixed rates or thresholds; rate vintage and currency explicit; no risk acceptance decision |
| Contract interpretation | Exclude from Calculations; Common Contracts and domain Contracts | No legal interpretation, enforceability, obligation administration or approval in mathematical API |

Migration gate: inventory existing callers and formula variants; compare units, precision, rounding, date conventions and failure semantics; prove equivalence with reference vectors before redirecting. Missing canonical API blocks migration; do not create fallback duplicate. Preserve existing paths and functionality until approved. OVL-048, 049, 070, 116, 152, 210 remain open; no finding closure claimed. No Common, Domains or Ledger Core changes. Proposed ownership only; no Rust implementation tested.
