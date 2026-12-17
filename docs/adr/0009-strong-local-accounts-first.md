# Strong local accounts before external identity providers

Ferrix has to be secure without an external identity provider. v1 therefore includes passkeys, TOTP and recovery codes, and OIDC moves behind v1. A user can have several identities from the start, so OIDC, LDAP, SAML and SCIM can be added without rebuilding accounts.

## Consequences

External identities are never linked to existing users by email address, because a foreign provider could take over accounts that way. Users link them in their profile.
