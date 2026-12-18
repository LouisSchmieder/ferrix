# Migrations

All migrations of Ferrix, in one sequence. Files are named `<version>_<description>.sql` and only go forward.

A merged migration is never changed, because databases that already applied it would be refused.
