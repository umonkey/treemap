-- Drop the legacy tree property table (#332).
-- The site history journal replaced it as the write target and holds the
-- imported rows, so nothing reads or writes it anymore.
-- Apply only after `migrate-tree-props` has run and reports zero imports.

BEGIN;

DROP INDEX IF EXISTS trees_props_tree_id;
DROP TABLE IF EXISTS trees_props;

COMMIT;
