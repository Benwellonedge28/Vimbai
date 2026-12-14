# Banking domain boundary — revision 41

Source: `rust/crates/domains/banking/BANKING-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Full continuation retrieval: 113133 characters; selected ownership passages reviewed. Design evidence, not a Rust implementation audit.

| Capability | Disposition in Calculations | Acceptance evidence |
|---|---|---|
| Bank reconciliation | Exclude lifecycle and matching; Banking owns reconciliation.rs | Side-specific signed adjustments; bank error not counted on both sides; zero difference not proof of completeness |
| Interest and amortisation | Delegate Common Financial Mathematics and Calendar; no local fallback | Zero rate, irregular dates, principal conservation, explicit day count |
| Fees | Delegate generic arithmetic; Banking supplies applicable terms | Fixed and percentage fees, explicit rounding, no invented tariff |
| FX | Delegate Financial Mathematics and Market Data; preserve unique treasury composition only | Missing rate fails explicitly, quote direction, same-currency identity |
| Balances | Consume explicit snapshots; no ledger replay or bank feed | Distinguish observed bank balance and posted ledger balance, as-of time and currency |
| Outstanding items | Exclude population selection and lifecycle | Historical population not limited to last reconciliation; no silent truncation |
| Reconciliation difference | Generic exact subtraction only, not competing reconciliation engine | Currency compatibility, signed operands, residual traceability |
| Matching | Banking owns policy and evidence; generic statistical algorithms delegate Statistics | Ambiguous match not automatically approved; no hidden thresholds |

Historical design findings include bank errors subtracted from both sides and outstanding items derived only from last reconciliation. Do not claim current implementation defects verified. Banking owns reconciliation evidence and approval; Accounting owns adjustment treatment; Ledger Core owns postings. Preserve exact decimal arithmetic. No connectivity, persistent records, transfer execution or scheduler in Calculations. No deletion or migration until consumer and algorithm equivalence tests pass. OVL-065, OVL-066, OVL-116 and OVL-210 remain open.
