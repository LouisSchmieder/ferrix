# External CI first, through a public API

What sets Ferrix apart is showing and comparing pipeline results, not executing pipelines. v1 therefore runs no pipelines: external CI systems send commit statuses and reports through the public API. Our own CI comes later and uses the same API.

## Considered Options

- **Built-in CI from v1:** effectively a second product, and isolating foreign code is the most security-critical part of a forge.
- **External CI only, forever:** leaves users operating a second system.

## Consequences

The later CI is meant to understand a documented subset of `.gitlab-ci.yml` and reject what it does not support. Whether Ferrix can speak the protocol of the official `gitlab-runner` instead of shipping its own runner is unverified and has to be researched, licence included, before that epic starts.
