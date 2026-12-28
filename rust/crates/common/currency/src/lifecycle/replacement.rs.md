# lifecycle/replacement.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is an event in `lifecycle/history.rs`; the change itself is `redenomination/event.rs`.

<!-- Currency successor identity never implies redenomination; planned design only, no implementation claimed. -->

# Ownership

This file owns verifiable transition mapping between distinct currency definitions.

# Does not own

This file does not own choosing settlement policy, issuing standards or making financial decisions.

# Invariants

Keep retired definition readable with original amount, scale and edition. A successor/replacement relationship only indicates lineage; conversion requires separately approved effective-rate rule and applicable transaction cutoff. Without evidence no 1:1 mapping.

# Integration

~~~text
Qualified currency editions and effective replacement decision
   ↓
Currency successor identity never implies redenomination
   ↓
Reference readers and conversion callers
~~~

# Scalability

Page edition history without deleting older identifiers.

# Determinism

Pin original/successor IDs and approved effective interval independent of display alias.

# Resource safety

Refuse unsupported migration instead of changing amounts.

# Errors

ReplacementRuleMissing, OutOfPeriod, SuccessorAmbiguous.

# Serialization

Original and successor IDs, relationship rule edition, effective cut and separate conversion basis.

# Testing

**Proposed; NotRun.** Old and new notes share a name; legacy amount stays readable, missing mapping means no conversion.
