## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`fulfilment`: how much of an order's resource was done by events in the same Book and the same unit; another unit is refused rather than converted (D141-C).

| Rule | Where it is tested |
| --- | --- |
| Ten ordered, six delivered, corrected to five | `a_correction_recorded_later_changes_the_later_reading_and_never_the_earlier_one_and_a_replay_counts_once` in `tests.rs` |

<!-- Original commitment fulfillment edge; planned design only, no implementation claimed. -->

# Ownership

This file owns linking separately qualified fulfilled occurrence to exact scoped commitment.

# Does not own

This file does not own operating goods movement or recognizing payable.

# Invariants

A transport acknowledgement or pending correction cannot qualify an additional fulfillment edge. Scope and commitment cause must match.

# Integration

~~~text
Original commitment and qualified fact receipt
   ↓
Original commitment fulfillment edge
   ↓
Fulfillment and outstanding view
~~~

# Scalability

Resolve by indexed source/target IDs with ordered bounded pages.

# Determinism

Pin both editions and original operation identity.

# Resource safety

Leave original history intact and do not generate movements.

# Errors

WrongCommitment, UnverifiedEffect and AlreadyApplied differ.

# Serialization

Store scoped edge, observed quantity and qualification reference separately.

# Testing

**Proposed; NotRun.** Original ten with six accepted yields four remaining; replay does not change quantity.
