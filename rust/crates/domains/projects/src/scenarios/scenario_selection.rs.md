<!-- Scenario Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `scenarios::scenario_selection` contract within Projects: Bind selector and decision evidence to exact scenario revision; selection does not activate changes. The planned target `src/scenarios/scenario_selection.rs` is declared in its pinned owner design, line 1935.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Bind selector and decision evidence to exact scenario revision; selection does not activate changes. For this family, evaluate candidates without side effects; advancement needs current command authority. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
pinned baseline and isolated proposed changes
   ↓
Scenario Selection
   ↓
reviewers and Projects change intake
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Use bounded batches with stable request identity and backpressure. Resuming an admitted request must not create another external effect.

# Determinism

Record exact inputs, approved arithmetic/rounding policy, cutoff and method edition. Changing assumptions yields a new result, never a rewrite of old facts.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including StalePromotion / InvalidAssumption. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: scenario_id, scenario_revision, source_revision, assumption_ids. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Original suite case: Compute a candidate finish with baseline A and propose promotion after baseline B replaces A. Keep the historical forecast at A and reject stale promotion. Neither simulating nor selecting creates a reservation or a posted entry. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Bind selector and decision evidence to exact scenario revision; selection does not activate changes.
