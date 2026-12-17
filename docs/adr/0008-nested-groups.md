# Nested groups with roles that only add up

Groups nest like in GitLab. A role applies to everything below, and a subgroup or project can raise it but never lower it: the highest role on the way up counts. This keeps the question "who has access?" answerable at a glance.

## Considered Options

- **Flat projects or one level of groups:** simpler, but unfamiliar to people coming from GitLab and hard to extend without changing URLs.
- **Overrides that lower a role:** flexible, but access becomes hard to follow, a typical source of security holes.

## Consequences

A project that a member of a parent group must not see has to live outside that group. Moving projects and groups changes access and is therefore not part of v1.
