# One crate per domain, in strict layers

Ferrix is a Cargo workspace with one crate per domain instead of a single crate. The compiler then enforces module boundaries, server code stays out of the WASM build, and agents can work in separate crates. Strict layering and a fixed order within the domain prevent dependency cycles; the rules are in [architecture.md](../architecture.md#crates).

## Considered Options

- **One crate:** the least ceremony, but boundaries hold only by convention and WASM needs conditional compilation everywhere.
- **Four crates** with the domain as modules: fewer boundaries to get wrong early on; passed over in favour of modularity.

## Consequences

Data that has to flow against the layering travels as a stored event. A new crate or a changed direction needs an ADR.
