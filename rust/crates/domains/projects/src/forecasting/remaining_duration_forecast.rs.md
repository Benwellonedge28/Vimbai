<!-- Projects remaining duration forecast contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `forecasting::remaining_duration_forecast` contract within Projects: Calculate remaining work against an explicit productivity basis; distinguish zero work from unavailable estimate.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no external dispatch, physical control, or financial effect.

# Invariants

Calculate remaining work against an explicit productivity basis; distinguish zero work from unavailable estimate. For this family, forecast never substitutes for a historical actual or approved baseline. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
verified cut, remaining work and explicit assumptions
   ↓
Projects remaining duration forecast contract
   ↓
Projects planning and reporting
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Record exact inputs, approved arithmetic/rounding policy, cutoff and method edition. Changing assumptions yields a new result, never a rewrite of old facts.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including InsufficientInputs / MixedBasis. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: assumption_set, method_version, horizon, requested_cut. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Compute a candidate finish with baseline A and propose promotion after baseline B replaces A. Keep the historical forecast at A and reject stale promotion. Neither simulating nor selecting creates a reservation or a posted entry. Verify the remaining duration forecast result tracks its own scoped evidence; an unavailable owner result stays unresolved.
