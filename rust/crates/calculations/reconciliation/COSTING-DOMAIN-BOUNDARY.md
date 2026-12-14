# Costing domain boundary — Revision 28

Evidence: `rust/crates/domains/costing/COSTING-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Continuation retrieval reached EOF (118734 returned characters). Extracted ownership statements reviewed; exhaustive algorithm equivalence remains open.

The design explicitly assigns pure reusable costing calculations to calculations/cost_accounting, preserves job settlement reuse, names equivalent_units as authoritative, and requires strengthening activity_based rather than duplicating it. Section 49 assigns orchestration and business context to Costing. Pure calculations cannot access databases, authentication, networks or mutable domain state.

| Capability | Disposition | Verification gate |
|---|---|---|
| Equivalent units | Retain specialised pure kernel | Weighted-average and FIFO reference cases; reconcile quantities and completion weights; reject invalid inputs |
| Activity-based costing | Retain specialised composition; delegate generic allocation | Cost conservation, zero-driver policy supplied explicitly, permutation invariance |
| Job settlement | Preserve one pure implementation and compatibility | Exact cost conservation, residual allocation and legacy consumer parity |
| Labour/material/overhead variance | Compare cost_accounting and variance; one implementation per equivalent formula | Sign convention, decomposition identity, exact totals, no double counting |
| Budgeted cost, cost centre, margin of safety, limiting factor, special order | Candidate specialised compositions; compare Common and Budgeting before retention | Explicit assumptions, zero denominator errors, dimensional consistency, canonical delegation |
| High-low and regression | Delegate general methods to Statistics; costing composition only if unique | Degenerate inputs, reference parity |
| Cost of capital and valuation | Delegate Common Financial Mathematics and Valuation | Canonical API parity; no fallback implementation |
| Cost objects, allocation policy, methodology, evidence and records | Costing domain | No persistence or domain state in pure API |
| Recognition and posting | Accounting and Ledger Core | No journal writes or recognition decisions |

Numerical contract: use canonical Money and quantity/rate types, explicit rounding and residual policy, no universal six-decimal internal ceiling. Missing inputs and stale market observations must be surfaced by caller; pure functions receive explicit data and return typed errors, never fetch data or inspect clocks. Generic allocation and solver algorithms remain canonical Common capabilities. No source migration or deletion authorised. OVL-063, OVL-064, OVL-079, OVL-116 and OVL-210 remain open pending equivalence and consumer tests.

Parallel full retrieval of Costing, Taxation and Risk exceeded tool-call budget; only Costing reached EOF in this revision. Accounting and Costing now have complete continuation retrieval; 47 domains remain. All 49 initial reads preserved.
