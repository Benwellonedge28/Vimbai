## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: each edition carries its source.

<!-- Scoped source locator disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting approved bibliography location fields without leaking restricted document links.

# Does not own

This file does not own access grants or artifact distribution.

# Invariants

Export view allows only locators covered by current audience; internal artifact addresses never fallback as citation URLs.

# Integration

~~~text
Registered source locator and publish scope
   ↓
Scoped source locator disclosure
   ↓
Portable reference exporter
~~~

# Scalability

Page only eligible references.

# Determinism

Pin resolver and release edition.

# Resource safety

Strip tokens/private URLs rather than serializing them as text.

# Errors

LocatorWithheld and LocatorUnavailable differ.

# Serialization

Store qualified locator kind and scoped citation fields.

# Testing

**Proposed; NotRun.** Restricted text authority can still allow an edition ID without exporting private file location.
