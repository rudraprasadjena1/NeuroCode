//! Filesystem scanning: .gitignore-aware walk, content-hash cache,
//! and parallel parsing of every changed file.

use crate::graph::ParsedFile;
use crate::languages::{parse_source, Lang};
use ignore::WalkBuilder;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub(crate) struct WorkItem {
    pub(crate) rel: String,
    pub(crate) abs: PathBuf,
    pub(crate) lang: Lang,
}

pub(crate) struct ScanOutcome {
    pub(crate) files: BTreeMap<String, ParsedFile>,
    pub(crate) langs: BTreeMap<String, Lang>,
    pub(crate) cache_hits: usize,
}

/// Walk `base` respecting .gitignore (even outside a git repo) and
/// yielding every source file with a supported extension, sorted.
pub(crate) fn collect_files(base: &Path, extra_excludes: &[String]) -> Vec<WorkItem> {
    // Directories that never contain workflow code worth graphing:
    // dependencies, build output, tool caches, generated scaffolding
    // (incl. Django migrations/collectstatic output).
    let mut skip_dirs: HashSet<String> = [
        ".git", ".hg", ".svn", ".idea", ".vscode",
        "target", "node_modules", "vendor", "deps",
        ".next", ".nuxt", ".svelte-kit", "dist", "build", "out", "bin", "obj", "_build",
        "coverage", "storybook-static", ".cache", ".turbo", ".terraform", ".gradle",
        "__pycache__", ".venv", "venv", ".tox", ".pytest_cache", ".mypy_cache",
        ".ruff_cache", ".eggs",
        "migrations", "staticfiles", "media",
        ".neurocode",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    skip_dirs.extend(extra_excludes.iter().cloned());
    let mut wb = WalkBuilder::new(base);
    wb.require_git(false)
        .hidden(true)
        .git_ignore(true)
        .filter_entry(move |e| {
            let name = e.file_name().to_string_lossy();
            // Skip our own root-level output folder (but not a legit
            // source folder named "output" deeper in the tree).
            !(name == "output" && e.depth() == 1)
                && !skip_dirs.contains(name.as_ref())
                && !name.ends_with(".egg-info")
        });
    let mut items: Vec<WorkItem> = Vec::new();
    for entry in wb.build() {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        let Some(lang) = Lang::from_path(entry.path()) else { continue };
        let file_name = entry.file_name().to_string_lossy();
        // Minified bundles and Django's generated manage.py stub are
        // never workflow code.
        if file_name.ends_with(".min.js") || file_name == "manage.py" {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(base)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .replace('\\', "/");
        items.push(WorkItem { rel, abs: entry.path().to_path_buf(), lang });
    }
    // Django's startproject package (settings.py next to wsgi.py or
    // asgi.py) is generated plumbing that runs the app, not workflow
    // code — skip the whole package folder.
    let mut scaffold_dirs: HashSet<PathBuf> = HashSet::new();
    for it in &items {
        if it.abs.file_name().map(|n| n == "settings.py").unwrap_or(false) {
            if let Some(dir) = it.abs.parent() {
                if dir.join("wsgi.py").exists() || dir.join("asgi.py").exists() {
                    scaffold_dirs.insert(dir.to_path_buf());
                }
            }
        }
    }
    if !scaffold_dirs.is_empty() {
        items.retain(|it| !scaffold_dirs.iter().any(|d| it.abs.starts_with(d)));
    }

    items.sort_by(|a, b| a.rel.cmp(&b.rel));
    items
}

// ------------------------------------------------------------------- cache

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CacheEntry {
    hash: String,
    parsed: ParsedFile,
}

#[derive(Serialize, Deserialize, Default)]
struct Cache {
    version: u32,
    files: BTreeMap<String, CacheEntry>,
}

fn fnv1a(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Parse every work item, reusing `<cache_dir>/cache.json` entries
/// whose content hash is unchanged (unless `force`).
pub(crate) fn scan_parsed(cache_dir: &Path, works: &[WorkItem], force: bool) -> ScanOutcome {
    let dir = cache_dir;
    let mut cache = Cache::default();
    if !force {
        if let Ok(text) = fs::read_to_string(dir.join("cache.json")) {
            if let Ok(c) = serde_json::from_str::<Cache>(&text) {
                if c.version == 2 {
                    cache = c;
                }
            }
        }
    }

    struct Done {
        rel: String,
        lang: Lang,
        hash: Option<String>,
        parsed: ParsedFile,
        cached: bool,
    }
    let results: Vec<Done> = works
        .par_iter()
        .map(|w| {
            let bytes = match fs::read(&w.abs) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("warning: cannot read {}: {}", w.abs.display(), e);
                    return Done {
                        rel: w.rel.clone(),
                        lang: w.lang,
                        hash: None,
                        parsed: ParsedFile::empty(w.lang),
                        cached: false,
                    };
                }
            };
            let hash = fnv1a(&bytes);
            if !force {
                if let Some(e) = cache.files.get(&w.rel) {
                    if e.hash == hash && e.parsed.language == w.lang.name() {
                        return Done {
                            rel: w.rel.clone(),
                            lang: w.lang,
                            hash: Some(hash),
                            parsed: e.parsed.clone(),
                            cached: true,
                        };
                    }
                }
            }
            Done {
                rel: w.rel.clone(),
                lang: w.lang,
                hash: Some(hash),
                parsed: parse_source(w.lang, &bytes, &w.rel),
                cached: false,
            }
        })
        .collect();

    let hits = results.iter().filter(|r| r.cached).count();
    let mut files: BTreeMap<String, ParsedFile> = BTreeMap::new();
    let mut langs: BTreeMap<String, Lang> = BTreeMap::new();
    let mut new_cache = Cache { version: 2, files: BTreeMap::new() };
    for r in results {
        langs.insert(r.rel.clone(), r.lang);
        if let Some(h) = &r.hash {
            new_cache.files.insert(
                r.rel.clone(),
                CacheEntry { hash: h.clone(), parsed: r.parsed.clone() },
            );
        }
        files.insert(r.rel, r.parsed);
    }
    if let Err(e) = fs::create_dir_all(&dir)
        .and_then(|_| fs::write(dir.join("cache.json"), serde_json::to_string_pretty(&new_cache).unwrap_or_default()))
    {
        eprintln!("warning: could not write cache: {e}");
    }

    ScanOutcome { files, langs, cache_hits: hits }
}
