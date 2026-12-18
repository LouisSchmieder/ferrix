-- Work that Ferrix does in the background. Completed jobs are deleted.
CREATE TABLE jobs (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind text NOT NULL,
    payload jsonb NOT NULL,
    -- Attempts so far, counted from the moment of reservation.
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    max_attempts integer NOT NULL CHECK (max_attempts > 0),
    -- The earliest time to run.
    run_at timestamptz NOT NULL DEFAULT now(),
    -- The worker that holds this identifier runs the job until the reservation expires.
    reservation_id uuid,
    reserved_until timestamptz,
    last_error text,
    -- Set once the job has finally failed.
    failed_at timestamptz,
    CHECK ((reservation_id IS NULL) = (reserved_until IS NULL)),
    CHECK (failed_at IS NULL OR reservation_id IS NULL)
);

CREATE INDEX jobs_waiting ON jobs (run_at, id) WHERE failed_at IS NULL;
