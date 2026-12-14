# Data domain boundary — revision 45

Source: rust/crates/domains/data/DATA-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 61,326 characters; selected ownership passages reviewed. Data owns mapping, projection, filtering, joining, normalisation, enrichment and generic dataset aggregation contracts. Reusable mathematical and statistical algorithms come from Common or authoritative computation providers. Aggregation preserves currency and unit semantics.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| Dataset selection and joins | Data; no Calculations implementation | Explicit input population; no implicit retrieval |
| Generic sum, weighted mean and variance | Delegate to Common Money/Statistics as applicable | Empty input, zero weights, missing observations and incompatible dimensions explicitly handled |
| Financial composition | Retain only unique pure formulas | Compare canonical APIs and reference vectors before migration |
| Streaming numerical reduction | Pure caller-owned accumulator only if unique; otherwise delegate | Batch/partition equivalence under declared precision and reduction order; no silent truncation |
| Currency/unit conversion | Common foundations; supplied observations | Reject incompatible dimensions and missing FX; no implicit unity |
| Duplicate observations | Data selects population; formula consumes explicit weights | No implicit deduplication of equal values; repeated observations tested |
| Persistence and distributed orchestration | Data/adapters/Runtime | No database, queue, network or task lifecycle in pure functions |
| Financial interpretation | Accounting and Ledger Core | Numerical aggregates never presented as authoritative posted balances |

Exact Money accumulation must conserve totals or expose residuals. Approximate statistics require declared tolerances and deterministic reduction policy; do not promise bitwise equality across arbitrary floating-point partition orders. Missing values are not zero. Cancellation and resource exhaustion must not return a partial result as complete. No arbitrary row cap. OVL-116 and OVL-210 remain open; canonical API availability and equivalence are migration blockers. No removal authorised. Common, Data and Ledger Core unchanged.
