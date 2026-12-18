-- The reservation that ended with the last failed attempt. A worker that got no answer when it stored
-- the failure recognises its own result by it, also while the job is reserved again.
ALTER TABLE jobs ADD COLUMN failed_reservation_id uuid;
