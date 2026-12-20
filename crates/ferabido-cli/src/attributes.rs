// SPDX-License-Identifier: MIT
//! Reading attributes in commands: which files and which tree
//! `ferabido_attr::Attributes` reads for a repository, and the computed
//! `builtin_objectmode` attribute.
//!
//! Tree source precedence (gitattributes(5), git(1) `--attr-source`,
//! git-config(1) `attr.tree`, checked against the `git` binary): a
//! command's own `--source`, then `--attr-source` / `GIT_ATTR_SOURCE`
//! (an unknown name is fatal), then `attr.tree` (an unknown name is
//! ignored). A name that resolves to something other than a tree-ish
//! stands for the empty tree.

use std::path::Path;

use ferabido_attr::{Attributes, Options, Source};
use ferabido_config::SystemEnv;
use ferabido_hash::ObjectId;
use ferabido_index::Index;
use ferabido_object::ObjectKind;

use crate::messages::check_attr as msg;
use crate::repository::Repo;
use crate::{Context, Die};

/// The files outside the work tree and `core.ignoreCase`.
pub fn options(repo: &crate::repo_objects::Repo) -> Options {
    config_options(&repo.config, Some(&repo.setup.common_dir))
}

/// The files outside the work tree by `config`; `common_dir` adds
/// `info/attributes`.
fn config_options(config: &ferabido_config::ConfigSet, common_dir: Option<&Path>) -> Options {
    ferabido_porcelain::worktree_content::attribute_options(
        config,
        common_dir,
        &SystemEnv::default(),
    )
}

/// The attributes outside a repository (`diff --no-index`): only the
/// system and the global file apply (checked against the `git` binary).
pub fn outside_repository(config: &ferabido_config::ConfigSet) -> Attributes<'static> {
    Attributes::new(&config_options(config, None), Source::None)
}

/// The tree attributes are read from instead of the work tree, if any:
/// `Some(None)` is the empty tree. `source` is a command's `--source`.
pub fn tree_source(
    ctx: &Context,
    repo: &mut Repo,
    source: Option<&str>,
) -> Result<Option<Option<ObjectId>>, Die> {
    if let Some(name) = source {
        let id = repo
            .resolve(name)
            .ok_or_else(|| Die::Fatal(msg::invalid_source(name)))?;
        return Ok(Some(repo.peel_to(id, ObjectKind::Tree)));
    }
    let env = ctx
        .attr_source
        .clone()
        .or_else(|| crate::argv::env_string("GIT_ATTR_SOURCE"));
    if let Some(name) = env {
        let id = repo
            .resolve(&name)
            .ok_or_else(|| Die::Fatal(msg::BAD_ATTR_SOURCE.into()))?;
        return Ok(Some(repo.peel_to(id, ObjectKind::Tree)));
    }
    if let Ok(Some(name)) = repo.config.string("attr.tree") {
        let name = name.to_string();
        if let Some(id) = repo.resolve(&name) {
            return Ok(Some(repo.peel_to(id, ObjectKind::Tree)));
        }
    }
    Ok(None)
}

/// The attributes of `repo` as git's porcelain reads them: from `tree`
/// (see [`tree_source`]) when given, else from the work tree with the
/// index as fall-back, else (bare) from the top-level files only. With
/// `cached`, `.gitattributes` come from the index alone.
pub fn open<'a>(
    repo: &'a Repo,
    index: &'a Index,
    tree: Option<Option<ObjectId>>,
    cached: bool,
) -> Attributes<'a> {
    let source = ferabido_porcelain::pathspec_attrs::source(
        repo.odb(),
        index,
        repo.setup.work_tree.as_deref(),
        tree,
        cached,
    );
    Attributes::new(&options(repo), source)
}

/// `builtin_objectmode` of `path` (relative to the top, no trailing `/`):
/// from the index entry with `cached` (`None` without one), else from the
/// file in the work tree (`root`), whose absence is fatal.
pub fn object_mode(
    root: &Path,
    index: &Index,
    path: &[u8],
    cached: bool,
) -> Result<Option<String>, Die> {
    ferabido_porcelain::pathspec_attrs::object_mode(root, index, path, cached).map_err(|e| {
        let err = ferabido_fs::messages::strerror(&e);
        Die::Fatal(msg::unable_to_stat(&String::from_utf8_lossy(path), &err))
    })
}

/// Evaluates the `attr:` magic of pathspecs for a command: the
/// attributes read lazily on first use, `builtin_objectmode` from the
/// work tree file, else from the index entry.
pub struct PathspecAttrs<'a> {
    inner: ferabido_porcelain::pathspec_attrs::PathspecAttrs<'a>,
}

impl<'a> PathspecAttrs<'a> {
    /// The tree source for `pathspec` (see [`tree_source`]), `None` when it
    /// has no `attr:` magic. Fails like git when `--attr-source` /
    /// `GIT_ATTR_SOURCE` names no object.
    #[allow(clippy::type_complexity)]
    pub fn prepare(
        ctx: &Context,
        repo: &mut Repo,
        pathspec: &ferabido_pathspec::Pathspec,
    ) -> Result<Option<Option<Option<ObjectId>>>, Die> {
        if !pathspec.items().iter().any(|i| i.attr().is_some()) {
            return Ok(None);
        }
        Ok(Some(tree_source(ctx, repo, None)?))
    }

    /// The evaluator; `tree` from [`PathspecAttrs::prepare`].
    pub fn new(repo: &'a Repo, index: &'a Index, tree: Option<Option<ObjectId>>) -> Self {
        static ENV: SystemEnv = SystemEnv { prefix: None };
        PathspecAttrs {
            inner: ferabido_porcelain::pathspec_attrs::PathspecAttrs::new(
                &repo.config,
                Some(&repo.setup.common_dir),
                &ENV,
                repo.odb(),
                index,
                repo.setup.work_tree.as_deref(),
                tree,
            ),
        }
    }

    /// Whether `path` meets the requirements of `spec`.
    pub fn check(&mut self, path: &[u8], spec: &ferabido_pathspec::AttrSpec) -> bool {
        let met = self.inner.check(path, spec);
        for w in self.inner.take_warnings() {
            eprintln!("{w}");
        }
        met
    }
}
