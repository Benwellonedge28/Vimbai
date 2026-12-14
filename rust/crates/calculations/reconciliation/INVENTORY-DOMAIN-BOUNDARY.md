# Inventory domain boundary — revision 52

Source: `rust/crates/domains/inventory/INVENTORY-DESIGN.md`, pinned repository commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Full continuation retrieval: 134569 characters; selected ownership passages reviewed. No Rust implementation inspected in this revision.

The source explicitly prohibits two independent FIFO, LIFO or weighted-average engines and identifies existing cost_accounting modules for activity-based costing, standard costing, material variances, equivalent units and production costs. It documents historical excess-sale consumption and negative ending quantities. Final reusable valuation placement is unresolved; the Assets NRV implementation and consumers must be traced.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| FIFO/LIFO | Preserve existing implementations pending equivalence and single-owner decision; Inventory owns layers and eligibility inputs | Explicit insufficient quantity; stable ordering including ties; consumed plus remaining equals original quantity and cost; no silent negative stock |
| Weighted average | Single canonical algorithm; exact Money and quantity inputs | Distinguish periodic and moving average; zero quantity explicit; residual conserved; returns use supplied basis |
| Equivalent units | Preserve specialised cost_accounting mathematics | FIFO and weighted-average process costing distinct; completion fractions validated; reconcile physical flow and cost |
| Activity-based and standard costing | Preserve specialised cost_accounting formulas; Costing selects drivers and policies | Driver totals reconcile; zero driver denominator explicit; no fabricated allocation |
| Material variances | Reconcile cost_accounting and variance packages | Explicit sign convention, comparable units, price/quantity decomposition reconciles total |
| Production losses and joint costs | Retain unique pure composition only | Normal/abnormal classification supplied externally; quantity and cost conservation; residual policy explicit |
| NRV | Delegate measurement to Common Valuation when available; Accounting owns assessment and recognition; trace Assets overlap | Supplied selling price and completion/selling costs; currency compatibility; no automatic posting; reversals policy external |
| Inventory layer lifecycle | Exclude from Calculations | No persistence, reservations, concurrent layer consumption, stock movements or posting; caller provides immutable snapshot and applies result atomically |
| Forecasting and units | Delegate Statistics and Units | No local forecasting or conversion fallback; missing canonical API blocks migration |

Pure numerical layer consumption may return a proposed allocation, never commit it. Framework eligibility (including LIFO restrictions), chronology policy, negative-stock policy and valuation recognition belong to authoritative domains. No hardcoded retrieval cap or silent truncation. Streaming and partitioning must preserve declared ordering and exact conservation; cancellation cannot return an authoritative partial result. Use exact Money, not f64, for monetary values. Six-decimal wire boundary does not impose internal precision. Test empty layers, exact exhaustion, excessive requests, fractional quantities, mixed currencies, equal timestamps, partial returns, zero denominators and rounding residuals. OVL-079, OVL-080, OVL-116 and OVL-210 remain open. No deletion or migration until consumer tracing, canonical API availability and equivalence are verified.
