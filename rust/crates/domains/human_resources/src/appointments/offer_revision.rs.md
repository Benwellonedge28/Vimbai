<!-- Offer edition successor; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact proposed term revision.

# Does not own

This file does not own accepting a fixed-term extension automatically.

# Invariants

An offered edit that extends end date requires separate acceptance; old operative end unchanged.

# Integration

~~~text
Prior operative terms and proposed amendment
   ↓
Offer edition successor
   ↓
Application and employment review
~~~

# Scalability

Page history by stable offer ID.

# Determinism

Pin old/new digest and proposal timeline.

# Resource safety

No alteration of already qualified time.

# Errors

AcceptanceMissing, StaleOffer.

# Serialization

Record proposal and active revision explicitly.

# Testing

**Proposed; NotRun.** Offer later end without acceptance; effective end remains old one.
