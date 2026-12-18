-- The reservations that ended because the attempt failed, at most one per attempt. A worker that got
-- no answer when it stored the failure recognises its own result by them, whatever happened since.
ALTER TABLE jobs ADD COLUMN failed_reservations uuid[] NOT NULL DEFAULT '{}';
