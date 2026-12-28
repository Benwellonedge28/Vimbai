# payroll_runs/registry.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The decimal places of the pay come from the register of currencies; an unknown currency is refused and no longer taken to have two.

> **Built 2026-12-26.** What the code does, its rules and its tests are on [the folder page](mod.rs.md). The rest of this page is the earlier design and
> asks for more than is built.

<!-- Approved run registry read model; planned design only, no implementation claimed. -->

# Ownership

This file owns track created and approved runs separately from external completion.

# Does not own

This file does not own performing payments or posting.

# Invariants

Exact original run receipt required; employee appointment doesn't generate registry run effect.

# Integration

~~~text
Original Payroll owner result and scoped period
   ↓
Approved run registry read model
   ↓
Payroll status view
~~~

# Scalability

Lookup authoritative stable run IDs only.

# Determinism

Bind owner ID, action and edition.

# Resource safety

No synthesized run ID from employment.

# Errors

RunUnverified.

# Serialization

Store run creation and optional posting receipt separately.

# Testing

**Proposed; NotRun.** Worker appointment with no run receipt remains no verified run.
