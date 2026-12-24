-- The people of the instance. No credentials: each kind of identity has a table of its own.
CREATE TABLE users (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Only lower case, so that usernames are unique regardless of case.
    username text NOT NULL UNIQUE CHECK (username ~ '^[a-z0-9][a-z0-9._-]{0,37}[a-z0-9]$'),
    display_name text NOT NULL,
    is_instance_admin boolean NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Not confirmed, so an address never proves who someone is.
CREATE TABLE email_addresses (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users (id),
    address text NOT NULL,
    is_primary boolean NOT NULL
);

-- Which letters outside ASCII have a lower case depends on the locale of the database.
CREATE UNIQUE INDEX email_addresses_address ON email_addresses (lower(address));
CREATE UNIQUE INDEX email_addresses_primary ON email_addresses (user_id) WHERE is_primary;
CREATE INDEX email_addresses_user ON email_addresses (user_id);

-- The identity "local password".
CREATE TABLE passwords (
    user_id bigint PRIMARY KEY REFERENCES users (id),
    -- Argon2id in the PHC format, with its salt and parameters.
    hash text NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE invitations (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- SHA-256 of the token in the link, which is not stored.
    token_hash bytea NOT NULL UNIQUE,
    grants_admin boolean NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    -- Without a time, it never expires.
    expires_at timestamptz,
    revoked_at timestamptz,
    used_at timestamptz,
    used_by bigint REFERENCES users (id),
    CHECK ((used_at IS NULL) = (used_by IS NULL)),
    CHECK (used_at IS NULL OR revoked_at IS NULL)
);
