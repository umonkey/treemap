-- Rename `tree_tags` to `trees_tags` for consistent table naming.
BEGIN;

ALTER TABLE `tree_tags` RENAME TO `trees_tags`;

DROP INDEX IF EXISTS `tree_tags_lookup`;
CREATE INDEX IF NOT EXISTS `trees_tags_lookup` ON `trees_tags` (`key`, `value`);

COMMIT;
