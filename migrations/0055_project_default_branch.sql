-- Protocol 5 (additive, feature `default_branch`): a workspace's own default branch.
--
-- * projects.default_branch: the branch new worktrees start from, merges go into and the
--   Code tab compares with (`project.update { default_branch }`). NULL: main, else master,
--   as before. A git branch name (`project::valid_branch_name`), at most 200 characters.
--
-- Additive only: nothing is rebuilt, changed or deleted.
ALTER TABLE projects ADD COLUMN default_branch TEXT CHECK(default_branch IS NULL OR length(default_branch) BETWEEN 1 AND 200);
