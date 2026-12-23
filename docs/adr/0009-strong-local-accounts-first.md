# Strong local accounts before external identity providers

Ferrix has to be secure without an external identity provider. v1 therefore includes passkeys, TOTP and recovery codes, and OIDC moves behind v1. A user can have several identities from the start, so OIDC, LDAP, SAML and SCIM can be added without rebuilding accounts.

## Consequences

External identities are never linked to existing users by email address, because a foreign provider could take over accounts that way. Users link them in their profile.

The table of users holds no credentials. Each kind of identity has a table of its own, starting with the password; passkeys and external identities add theirs. There is no general table for all kinds, because they share hardly any columns. In the code of `ferrix-accounts`, signing in sits behind the term identity, so that a new kind changes neither users nor sessions.

A user can have several email addresses, one of them primary. Ferrix does not confirm them, so an address never proves who someone is.
