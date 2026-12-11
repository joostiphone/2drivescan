//! Cleanup suggestions: well-known places where space piles up (caches,
//! build output, old phone backups, the Trash, old downloads).
//!
//! Suggestions come from the scan that is open; nothing extra is read from
//! disk. They are only suggestions: the user reviews them in the Collector,
//! and anything removed goes to the Trash.
//!
//! Safety model:
//! - Only items inside the home folder are ever suggested. Places that need
//!   admin rights or belong to the system are shown as information only.
//! - Every item passes [`allowed`], whichever rule found it: photo libraries,
//!   mail, keychains, iCloud Drive, password managers and whole app-data
//!   folders are never suggested, not even partly.
//! - Every place has a [`Safety`] level. `Safe` places are rebuilt or
//!   downloaded again automatically and are preselected; `Review` places
//!   lose something (the UI says what) and are never preselected.
//!
//! `docs/cleanup-rules.md` lists every rule with the documentation it is based
//! on; a test checks that the list is complete.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use scan_core::{Kind, Node, NodeId, Tree};
use serde::Serialize;

/// Suggestions smaller than this are not worth showing.
const MIN_SIZE: u64 = 20 * 1024 * 1024;
/// Most items handed to the Collector for one suggestion.
const MAX_ITEMS: usize = 5000;
/// Downloads not modified for this long count as old.
const OLD_DOWNLOAD_DAYS: u64 = 90;
/// How deep below its place an app cache folder may be:
/// `Google/Chrome/User Data/Default/Cache` is 5 levels below `AppData/Local`.
const APP_CACHE_DEPTH: usize = 5;

/// How safe it is to remove what a place holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Safety {
    /// Rebuilt or downloaded again automatically when needed: preselected.
    Safe,
    /// Removing it loses something (the UI says what): never preselected.
    Review,
    /// Shown for information only; nothing can be collected (the Trash,
    /// places that need admin rights, disk images of virtual machines).
    Info,
}

#[derive(Clone, Copy)]
enum Rule {
    /// Everything inside the folder can go; the folder itself stays.
    Contents,
    /// Shown for information only.
    Info,
    /// Project folders with this name below the home folder (`node_modules`).
    Named(&'static str),
    /// Project folders with this name whose parent folder holds one of the
    /// marker files (`target` next to `Cargo.toml`). Never a bare name.
    NamedWithMarker(&'static str, &'static [&'static str]),
    /// Project folders with one of these names that hold the marker file
    /// (a Python virtual environment holds `pyvenv.cfg`).
    NamedContaining(&'static [&'static str], &'static str),
    /// Folders with one of these names at most this many levels below the
    /// place (the cache folders of Chromium-based browsers and Electron apps).
    NamedUnder(&'static [&'static str], usize),
    /// The folder with this name inside each folder of the place
    /// (Flatpak: `.var/app/<app id>/cache`).
    InEachChild(&'static str),
    /// Files in the folder (and below) not modified for this many days.
    OldFiles(u64),
}

struct Place {
    key: &'static str,
    /// Relative to the home folder, or absolute when starting with `/` or a
    /// drive letter (absolute places are always information only).
    path: &'static str,
    rule: Rule,
    safety: Safety,
    /// The app that uses the files should be closed first.
    close_app: bool,
}

const fn safe(key: &'static str, path: &'static str) -> Place {
    Place {
        key,
        path,
        rule: Rule::Contents,
        safety: Safety::Safe,
        close_app: false,
    }
}

const fn review(key: &'static str, path: &'static str) -> Place {
    Place {
        key,
        path,
        rule: Rule::Contents,
        safety: Safety::Review,
        close_app: false,
    }
}

const fn info(key: &'static str, path: &'static str) -> Place {
    Place {
        key,
        path,
        rule: Rule::Info,
        safety: Safety::Info,
        close_app: false,
    }
}

impl Place {
    const fn rule(mut self, rule: Rule) -> Place {
        self.rule = rule;
        self
    }

    const fn close_app(mut self) -> Place {
        self.close_app = true;
        self
    }
}

/// Cache folders of Chromium-based browsers and Electron apps. The profile
/// next to them (history, cookies, logins, extensions) is left alone.
const CHROMIUM_CACHES: &[&str] = &["Cache", "Code Cache", "GPUCache", "CachedData"];
/// "Cache" is a common name and "CachedData" is VS Code's own: these only
/// count next to a Chromium profile folder.
const NEEDS_SIBLING: &[&str] = &["Cache", "CachedData"];
/// Folders that show a Chromium or Electron profile.
const CHROMIUM_SIBLINGS: &[&str] = &[
    "Code Cache",
    "GPUCache",
    "Local Storage",
    "Session Storage",
    "IndexedDB",
    "blob_storage",
    "Service Worker",
];
/// Usual names of a Python virtual environment in a project.
const VENV_NAMES: &[&str] = &[".venv", "venv", "env"];

const NODE_MODULES: Place = review("node_modules", "").rule(Rule::Named("node_modules"));
const BUILD_TARGET: Place =
    safe("build_output", "").rule(Rule::NamedWithMarker("target", &["Cargo.toml", "pom.xml"]));
const BUILD_GRADLE: Place = safe("build_output", "").rule(Rule::NamedWithMarker(
    "build",
    &["build.gradle", "build.gradle.kts"],
));
const PYTHON_VENV: Place =
    review("python_venv", "").rule(Rule::NamedContaining(VENV_NAMES, "pyvenv.cfg"));
const OLD_DOWNLOADS: Place =
    review("old_downloads", "Downloads").rule(Rule::OldFiles(OLD_DOWNLOAD_DAYS));

/// Places are checked in this order; an item goes to the first place that
/// finds it.
const MAC_PLACES: &[Place] = &[
    safe("caches", "Library/Caches"),
    review("logs", "Library/Logs"),
    safe("xcode_derived", "Library/Developer/Xcode/DerivedData"),
    review("xcode_archives", "Library/Developer/Xcode/Archives"),
    review(
        "xcode_device_support",
        "Library/Developer/Xcode/iOS DeviceSupport",
    ),
    review(
        "xcode_device_support",
        "Library/Developer/Xcode/watchOS DeviceSupport",
    ),
    review(
        "xcode_device_support",
        "Library/Developer/Xcode/tvOS DeviceSupport",
    ),
    safe("simulator_caches", "Library/Developer/CoreSimulator/Caches"),
    safe("ipsw", "Library/iTunes/iPhone Software Updates"),
    safe("ipsw", "Library/iTunes/iPad Software Updates"),
    review(
        "mail_downloads",
        "Library/Containers/com.apple.mail/Data/Library/Mail Downloads",
    ),
    review("mail_downloads", "Library/Mail Downloads"),
    review(
        "ios_backups",
        "Library/Application Support/MobileSync/Backup",
    ),
    safe("npm_cache", ".npm/_cacache"),
    safe("pnpm_store", "Library/pnpm/store"),
    safe("yarn_cache", ".yarn/berry/cache"),
    safe("gradle_cache", ".gradle/caches"),
    safe("gradle_wrapper", ".gradle/wrapper/dists"),
    review("maven_repo", ".m2/repository"),
    safe("cargo_cache", ".cargo/registry/cache"),
    safe("cargo_cache", ".cargo/registry/src"),
    safe("go_cache", "go/pkg/mod/cache/download"),
    safe("nuget_cache", ".nuget/packages"),
    safe("nuget_cache", ".local/share/NuGet/v3-cache"),
    safe("app_caches", "Library/Application Support")
        .rule(Rule::NamedUnder(CHROMIUM_CACHES, APP_CACHE_DEPTH))
        .close_app(),
    NODE_MODULES,
    BUILD_TARGET,
    BUILD_GRADLE,
    PYTHON_VENV,
    OLD_DOWNLOADS,
    info("trash", ".Trash"),
    info(
        "docker_disk",
        "Library/Containers/com.docker.docker/Data/vms",
    ),
];

const WINDOWS_PLACES: &[Place] = &[
    safe("temp", "AppData/Local/Temp"),
    safe("inet_cache", "AppData/Local/Microsoft/Windows/INetCache"),
    safe("shader_cache", "AppData/Local/D3DSCache").close_app(),
    safe("shader_cache", "AppData/Local/NVIDIA/DXCache").close_app(),
    safe("shader_cache", "AppData/Local/NVIDIA/GLCache").close_app(),
    safe("shader_cache", "AppData/Local/AMD/DxCache").close_app(),
    safe("shader_cache", "AppData/Local/AMD/GLCache").close_app(),
    safe("shader_cache", "AppData/Local/AMD/VkCache").close_app(),
    review("crash_dumps", "AppData/Local/CrashDumps"),
    review(
        "wer_reports",
        "AppData/Local/Microsoft/Windows/WER/ReportArchive",
    ),
    review(
        "wer_reports",
        "AppData/Local/Microsoft/Windows/WER/ReportQueue",
    ),
    safe("npm_cache", "AppData/Local/npm-cache"),
    safe("pnpm_store", "AppData/Local/pnpm/store"),
    safe("yarn_cache", "AppData/Local/Yarn/Cache"),
    safe("yarn_cache", ".yarn/berry/cache"),
    safe("pip_cache", "AppData/Local/pip/Cache"),
    safe("gradle_cache", ".gradle/caches"),
    safe("gradle_wrapper", ".gradle/wrapper/dists"),
    review("maven_repo", ".m2/repository"),
    safe("cargo_cache", ".cargo/registry/cache"),
    safe("cargo_cache", ".cargo/registry/src"),
    safe("go_cache", "go/pkg/mod/cache/download"),
    safe("go_cache", "AppData/Local/go-build"),
    safe("nuget_cache", ".nuget/packages"),
    safe("nuget_cache", "AppData/Local/NuGet/v3-cache"),
    safe("app_caches", "AppData/Local")
        .rule(Rule::NamedUnder(CHROMIUM_CACHES, APP_CACHE_DEPTH))
        .close_app(),
    safe("app_caches", "AppData/Roaming")
        .rule(Rule::NamedUnder(CHROMIUM_CACHES, APP_CACHE_DEPTH))
        .close_app(),
    NODE_MODULES,
    BUILD_TARGET,
    BUILD_GRADLE,
    PYTHON_VENV,
    OLD_DOWNLOADS,
    info("trash", "C:/$Recycle.Bin"),
    info("windows_update", "C:/Windows/SoftwareDistribution/Download"),
    info("windows_temp", "C:/Windows/Temp"),
    info("wer_system", "C:/ProgramData/Microsoft/Windows/WER"),
    info("docker_disk", "AppData/Local/Docker/wsl"),
];

const LINUX_PLACES: &[Place] = &[
    safe("caches", ".cache"),
    safe("npm_cache", ".npm/_cacache"),
    safe("pnpm_store", ".local/share/pnpm/store"),
    safe("yarn_cache", ".yarn/berry/cache"),
    safe("gradle_cache", ".gradle/caches"),
    safe("gradle_wrapper", ".gradle/wrapper/dists"),
    review("maven_repo", ".m2/repository"),
    safe("cargo_cache", ".cargo/registry/cache"),
    safe("cargo_cache", ".cargo/registry/src"),
    safe("go_cache", "go/pkg/mod/cache/download"),
    safe("nuget_cache", ".nuget/packages"),
    safe("nuget_cache", ".local/share/NuGet/v3-cache"),
    safe("app_caches", ".config")
        .rule(Rule::NamedUnder(CHROMIUM_CACHES, APP_CACHE_DEPTH))
        .close_app(),
    safe("flatpak_caches", ".var/app")
        .rule(Rule::InEachChild("cache"))
        .close_app(),
    NODE_MODULES,
    BUILD_TARGET,
    BUILD_GRADLE,
    PYTHON_VENV,
    OLD_DOWNLOADS,
    info("trash", ".local/share/Trash"),
    info("journal", "/var/log/journal"),
    info("docker_disk", ".docker/desktop/vms"),
];

fn places() -> &'static [Place] {
    if cfg!(target_os = "macos") {
        MAC_PLACES
    } else if cfg!(windows) {
        WINDOWS_PLACES
    } else {
        LINUX_PLACES
    }
}

// ------------------------------------------------------------------ protection

/// Parts of folder names (lowercase) that are never suggested, nor anything
/// inside them: password managers and key stores.
const SENSITIVE_NAME_PARTS: &[&str] = &[
    "1password",
    "agilebits",
    "bitwarden",
    "keepass",
    "lastpass",
    "dashlane",
    "enpass",
    "nordpass",
    "keeper",
    "roboform",
    "protonpass",
    "proton pass",
    "passbolt",
    "2secret",
    "keychain",
    "keyring",
    "kwallet",
    "passwords",
    "password-store",
    "gnupg",
];
/// Name endings (lowercase) of data that is never suggested, nor any folder
/// holding it: Photos libraries, keychains and password databases.
const SENSITIVE_SUFFIXES: &[&str] = &[
    ".photoslibrary",
    ".keychain",
    ".keychain-db",
    ".kdbx",
    ".kdb",
    ".1pux",
    ".opvault",
    ".agilekeychain",
];
/// Folders below the home folder (lowercase) never suggested, nor anything in them.
const PROTECTED: &[&[&str]] = &[
    &["library", "mail"],
    &["library", "keychains"],
    &["library", "mobile documents"],
    &["library", "messages"],
    &[".ssh"],
    &["appdata", "roaming", "microsoft", "protect"],
    &["appdata", "roaming", "microsoft", "credentials"],
    &["appdata", "local", "microsoft", "credentials"],
    &["appdata", "local", "microsoft", "vault"],
];
/// Mail keeps its mailboxes in its container too: only Mail Downloads may go.
const MAIL_CONTAINER: &[&str] = &["library", "containers", "com.apple.mail"];
const MAIL_DOWNLOADS: &[&str] = &[
    "library",
    "containers",
    "com.apple.mail",
    "data",
    "library",
    "mail downloads",
];
/// Folders (lowercase, below the home folder) never suggested as a whole;
/// some of what is inside may be.
const NEVER_WHOLE: &[&[&str]] = &[
    &[],
    &["library"],
    &["library", "containers"],
    &["library", "group containers"],
    &["library", "application support"],
    &["appdata"],
    &["appdata", "local"],
    &["appdata", "locallow"],
    &["appdata", "roaming"],
    &[".config"],
    &[".local"],
    &[".local", "share"],
];

fn sensitive_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    SENSITIVE_NAME_PARTS.iter().any(|p| lower.contains(p)) || sensitive_suffix(name)
}

fn sensitive_suffix(name: &str) -> bool {
    let name = name.as_bytes();
    SENSITIVE_SUFFIXES.iter().any(|s| {
        name.len() >= s.len() && name[name.len() - s.len()..].eq_ignore_ascii_case(s.as_bytes())
    })
}

/// Whether anything below `id` is protected data (a Photos library inside a
/// folder, a password database).
fn holds_sensitive(tree: &Tree, id: NodeId) -> bool {
    let mut found = false;
    tree.for_each_descendant(id, |_, n| found |= sensitive_suffix(&n.name));
    found
}

fn starts_with(rel: &[String], prefix: &[&str]) -> bool {
    rel.len() >= prefix.len() && rel.iter().zip(prefix).all(|(a, b)| a == b)
}

/// Whether an item at `rel` (lowercase path below the home folder) may be
/// suggested at all.
fn allowed(rel: &[String]) -> bool {
    if NEVER_WHOLE
        .iter()
        .any(|w| rel.len() == w.len() && starts_with(rel, w))
    {
        return false;
    }
    if rel.iter().any(|c| sensitive_name(c)) {
        return false;
    }
    // Protected folders, what is inside them, and the folders around them.
    let related = |p: &[&str]| {
        starts_with(rel, p) || (rel.len() < p.len() && rel.iter().zip(p).all(|(a, b)| a == b))
    };
    if PROTECTED.iter().any(|p| related(p)) {
        return false;
    }
    if starts_with(rel, MAIL_CONTAINER)
        && !(starts_with(rel, MAIL_DOWNLOADS) && rel.len() > MAIL_DOWNLOADS.len())
    {
        return false;
    }
    true
}

/// Path of `id` below `home`, lowercase; `None` outside the home folder.
fn rel_to_home(tree: &Tree, id: NodeId, home: &Path) -> Option<Vec<String>> {
    let path = tree.path_of(id);
    let mut parts = path.components();
    for h in home.components() {
        let p = parts.next()?;
        if !p
            .as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&h.as_os_str().to_string_lossy())
        {
            return None;
        }
    }
    Some(
        parts
            .map(|p| p.as_os_str().to_string_lossy().to_lowercase())
            .collect(),
    )
}

/// Whether to look inside a folder for project folders (`node_modules`,
/// build output, virtual environments). App data, hidden folders (tools keep
/// their own installs there), app bundles and protected data are skipped.
fn enter_project_dir(name: &str, depth: usize) -> bool {
    let top_level = ["library", "appdata", "applications"];
    !(name.starts_with('.')
        || name == "node_modules"
        || name.to_lowercase().ends_with(".app")
        || (depth == 1 && top_level.contains(&name.to_lowercase().as_str()))
        || sensitive_name(name))
}

// ------------------------------------------------------------------ suggestions

#[derive(Serialize)]
pub struct Suggestion {
    /// Identifies the text shown for it (translated in the UI).
    pub key: &'static str,
    /// Folder to open when the suggestion is clicked, if there is one.
    pub focus: Option<NodeId>,
    pub path: Option<String>,
    pub size: u64,
    /// Number of items the suggestion covers.
    pub count: usize,
    /// Items to put in the Collector (empty for information-only suggestions).
    pub ids: Vec<NodeId>,
    /// More items exist than were put in `ids`.
    pub truncated: bool,
    /// Only information: nothing to collect (the Trash).
    pub info: bool,
    pub safety: Safety,
    /// Selected from the start: only for `Safety::Safe`.
    pub preselect: bool,
    /// The app that uses the files should be closed first.
    pub close_app: bool,
}

fn resolve(home: Option<&Path>, path: &str) -> Option<PathBuf> {
    if is_absolute(path) {
        Some(PathBuf::from(path))
    } else {
        Some(home?.join(path))
    }
}

fn is_absolute(path: &str) -> bool {
    path.starts_with('/') || path.get(1..2) == Some(":")
}

/// Folders below `start` for which `matches` holds. A match is not looked
/// inside, and neither is a folder that `enter` turns down or one deeper
/// than `max_depth` (children of `start` are at `first_depth`).
fn find_dirs(
    tree: &Tree,
    start: NodeId,
    first_depth: usize,
    max_depth: usize,
    matches: impl Fn(NodeId, &Node) -> bool,
    enter: impl Fn(&Node, usize) -> bool,
) -> Vec<NodeId> {
    let mut out = Vec::new();
    let Some(node) = tree.get(start) else {
        return out;
    };
    let mut stack: Vec<(NodeId, usize)> = node.children.iter().map(|&c| (c, first_depth)).collect();
    while let Some((id, depth)) = stack.pop() {
        let Some(n) = tree.get(id) else { continue };
        if n.removed || n.kind != Kind::Dir {
            continue;
        }
        if matches(id, n) {
            out.push(id);
        } else if depth < max_depth && enter(n, depth) {
            stack.extend(n.children.iter().map(|&c| (c, depth + 1)));
        }
    }
    out
}

fn has_file(tree: &Tree, dir: NodeId, names: &[&str]) -> bool {
    tree.get(dir).is_some_and(|d| {
        d.children.iter().any(|&c| {
            tree.get(c).is_some_and(|n| {
                !n.removed && matches!(n.kind, Kind::File | Kind::Link) && names.contains(&&*n.name)
            })
        })
    })
}

fn has_dir(tree: &Tree, dir: NodeId, names: &[&str]) -> bool {
    tree.get(dir).is_some_and(|d| {
        d.children.iter().any(|&c| {
            tree.get(c)
                .is_some_and(|n| !n.removed && n.kind == Kind::Dir && names.contains(&&*n.name))
        })
    })
}

/// Where to look for project folders: the home folder, or the scanned folder
/// when that lies inside the home folder (with its depth below home).
fn project_start(tree: &Tree, home: &Path) -> Option<(NodeId, usize)> {
    if let Some(id) = tree.find_path(home) {
        return Some((id, 0));
    }
    let rel = tree.root_path().strip_prefix(home).ok()?;
    let mut depth = 0;
    for part in rel.components() {
        depth += 1;
        if !enter_project_dir(&part.as_os_str().to_string_lossy(), depth) {
            return None;
        }
    }
    Some((tree.root(), depth))
}

/// Items already taken by an earlier place: nothing is suggested twice.
#[derive(Default)]
struct Claims {
    taken: HashSet<NodeId>,
    /// Taken items and everything above them.
    covering: HashSet<NodeId>,
}

impl Claims {
    fn claim(&mut self, tree: &Tree, id: NodeId) -> bool {
        if self.covering.contains(&id) {
            return false;
        }
        let chain = tree.ancestors(id);
        if chain.iter().any(|a| self.taken.contains(a)) {
            return false;
        }
        self.taken.insert(id);
        self.covering.extend(chain);
        true
    }
}

/// What one suggestion has gathered so far (places with the same key add up).
struct Gathered {
    key: &'static str,
    safety: Safety,
    close_app: bool,
    focus: Option<(NodeId, u64)>,
    size: u64,
    count: usize,
    items: Vec<(u64, NodeId)>,
}

/// Candidates a collecting rule finds for one place, before the safety checks.
fn candidates(tree: &Tree, home: &Path, place: &Place) -> (Option<NodeId>, Vec<NodeId>) {
    let base = || {
        tree.find_path(&home.join(place.path)).filter(|&id| {
            tree.get(id)
                .is_some_and(|n| n.kind == Kind::Dir && !n.removed)
        })
    };
    match place.rule {
        Rule::Info => (None, Vec::new()),
        Rule::Contents => match base() {
            Some(id) => (
                Some(id),
                tree.get(id).map(|n| n.children.clone()).unwrap_or_default(),
            ),
            None => (None, Vec::new()),
        },
        Rule::Named(name) => (None, project_dirs(tree, home, |_, n| &*n.name == name)),
        Rule::NamedWithMarker(name, markers) => (
            None,
            project_dirs(tree, home, |_, n| {
                &*n.name == name && has_file(tree, n.parent, markers)
            }),
        ),
        Rule::NamedContaining(names, marker) => (
            None,
            project_dirs(tree, home, |id, n| {
                names.contains(&&*n.name) && has_file(tree, id, &[marker])
            }),
        ),
        Rule::NamedUnder(names, depth) => match base() {
            Some(id) => {
                let found = find_dirs(
                    tree,
                    id,
                    1,
                    depth,
                    |_, n| {
                        names.contains(&&*n.name)
                            && (!NEEDS_SIBLING.contains(&&*n.name)
                                || has_dir(tree, n.parent, CHROMIUM_SIBLINGS))
                    },
                    |n, _| !sensitive_name(&n.name),
                );
                (Some(id), found)
            }
            None => (None, Vec::new()),
        },
        Rule::InEachChild(name) => match base() {
            Some(id) => {
                let found = find_dirs(
                    tree,
                    id,
                    1,
                    2,
                    |_, n| &*n.name == name,
                    |n, _| !sensitive_name(&n.name),
                )
                .into_iter()
                .filter(|&c| tree.get(c).is_some_and(|n| n.parent != id))
                .collect();
                (Some(id), found)
            }
            None => (None, Vec::new()),
        },
        Rule::OldFiles(days) => match base() {
            Some(id) if tree.has_file_dates() => {
                let cutoff = SystemTime::now()
                    .checked_sub(Duration::from_secs(days * 86_400))
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos() as i64);
                let mut files = Vec::new();
                tree.for_each_descendant(id, |cid, n| {
                    if n.kind != Kind::Dir
                        && n.kind != Kind::Hidden
                        && n.mtime != 0
                        && n.mtime < cutoff
                    {
                        files.push(cid);
                    }
                });
                (Some(id), files)
            }
            _ => (None, Vec::new()),
        },
    }
}

/// Project folders below the home folder for which `matches` holds.
fn project_dirs(tree: &Tree, home: &Path, matches: impl Fn(NodeId, &Node) -> bool) -> Vec<NodeId> {
    let Some((start, depth)) = project_start(tree, home) else {
        return Vec::new();
    };
    find_dirs(tree, start, depth + 1, usize::MAX, matches, |n, d| {
        enter_project_dir(&n.name, d)
    })
}

/// Suggestions for the scan that is open, largest first.
pub fn suggestions(tree: &Tree, home: Option<&Path>) -> Vec<Suggestion> {
    collect(tree, home, places(), MIN_SIZE)
}

fn collect(tree: &Tree, home: Option<&Path>, places: &[Place], min_size: u64) -> Vec<Suggestion> {
    let mut gathered: Vec<Gathered> = Vec::new();
    let mut claims = Claims::default();
    for place in places {
        let entry = |gathered: &mut Vec<Gathered>| -> usize {
            if let Some(i) = gathered.iter().position(|g| g.key == place.key) {
                gathered[i].close_app |= place.close_app;
                return i;
            }
            gathered.push(Gathered {
                key: place.key,
                safety: place.safety,
                close_app: place.close_app,
                focus: None,
                size: 0,
                count: 0,
                items: Vec::new(),
            });
            gathered.len() - 1
        };
        if place.safety == Safety::Info || is_absolute(place.path) {
            // Information only: never collected, so it may lie anywhere.
            let Some(path) = resolve(home, place.path) else {
                continue;
            };
            let Some(id) = tree.find_path(&path) else {
                continue;
            };
            let Some(node) = tree.get(id).filter(|n| n.kind == Kind::Dir && !n.removed) else {
                continue;
            };
            let i = entry(&mut gathered);
            let g = &mut gathered[i];
            g.safety = Safety::Info;
            g.size += node.size;
            g.count += node
                .children
                .iter()
                .filter(|&&c| tree.get(c).is_some_and(|n| !n.removed))
                .count();
            if g.focus.is_none_or(|(_, s)| node.size > s) {
                g.focus = Some((id, node.size));
            }
            continue;
        }
        let Some(home) = home else { continue };
        let (focus, found) = candidates(tree, home, place);
        let mut items = Vec::new();
        for id in found {
            let Some(n) = tree.get(id) else { continue };
            if n.removed || n.kind == Kind::Hidden {
                continue;
            }
            let Some(rel) = rel_to_home(tree, id, home) else {
                continue;
            };
            if allowed(&rel)
                && !(n.kind == Kind::Dir && holds_sensitive(tree, id))
                && claims.claim(tree, id)
            {
                items.push((n.size, id));
            }
        }
        if items.is_empty() {
            continue;
        }
        let size: u64 = items.iter().map(|&(s, _)| s).sum();
        let i = entry(&mut gathered);
        let g = &mut gathered[i];
        g.size += size;
        g.count += items.len();
        g.items.extend(items);
        if let Some(f) = focus {
            if g.focus.is_none_or(|(_, s)| size > s) {
                g.focus = Some((f, size));
            }
        }
    }
    let mut out: Vec<Suggestion> = gathered
        .into_iter()
        .filter(|g| g.size >= min_size && g.count > 0)
        .map(|mut g| {
            g.items.sort_by_key(|&(size, _)| std::cmp::Reverse(size));
            let truncated = g.items.len() > MAX_ITEMS;
            let focus = g.focus.map(|(id, _)| id);
            Suggestion {
                key: g.key,
                focus,
                path: focus.map(|id| tree.path_of(id).display().to_string()),
                size: g.size,
                count: g.count,
                ids: g
                    .items
                    .into_iter()
                    .take(MAX_ITEMS)
                    .map(|(_, id)| id)
                    .collect(),
                truncated,
                info: g.safety == Safety::Info,
                safety: g.safety,
                preselect: g.safety == Safety::Safe,
                close_app: g.close_app,
            }
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.size));
    out
}

// ------------------------------------------------------------------ CSV export

/// Files at least this big get their own row; folders always do.
pub const CSV_MIN_FILE: u64 = 1_000_000;
const CSV_MAX_ROWS: usize = 1_000_000;

/// Writes the folders (and files of at least [`CSV_MIN_FILE`] bytes) below
/// `id` as CSV, parents before their children, largest first. Returns the
/// number of rows.
pub fn write_csv(tree: &Tree, id: NodeId, out: &mut impl std::io::Write) -> std::io::Result<usize> {
    // UTF-8 byte order mark: spreadsheet apps then read names correctly.
    out.write_all("\u{feff}Path,Type,Size (bytes),Size,Items,Modified\n".as_bytes())?;
    let mut rows = 0;
    let mut stack: Vec<(NodeId, String)> = vec![(id, tree.path_of(id).display().to_string())];
    let sep = std::path::MAIN_SEPARATOR;
    while let Some((cur, path)) = stack.pop() {
        let Some(n) = tree.get(cur) else { continue };
        let kind = scan_core::kind_str(n.kind);
        let kind = if kind == "dir" { "folder" } else { kind };
        let modified = if n.kind == Kind::Dir {
            String::new()
        } else {
            date(n.mtime)
        };
        writeln!(
            out,
            "{},{},{},{},{},{}",
            quote(&path),
            kind,
            n.size,
            human(n.size),
            n.items,
            modified
        )?;
        rows += 1;
        if rows >= CSV_MAX_ROWS {
            break;
        }
        // Reverse, so the largest child comes off the stack first.
        for &c in n.children.iter().rev() {
            let Some(child) = tree.get(c) else { continue };
            if child.kind == Kind::Dir || child.size >= CSV_MIN_FILE {
                let name = if child.kind == Kind::Hidden {
                    "(hidden space)"
                } else {
                    &child.name
                };
                let p = if path.ends_with(sep) {
                    format!("{path}{name}")
                } else {
                    format!("{path}{sep}{name}")
                };
                stack.push((c, p));
            }
        }
    }
    Ok(rows)
}

fn quote(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1000.0 && i < UNITS.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    if i == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

/// YYYY-MM-DD (UTC) for a time in nanoseconds since the Unix epoch.
fn date(ns: i64) -> String {
    if ns <= 0 {
        return String::new();
    }
    // Days to civil date (Howard Hinnant's algorithm).
    let z = ns.div_euclid(86_400 * 1_000_000_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_sizes_format_like_a_spreadsheet_expects() {
        assert_eq!(date(0), "");
        assert_eq!(date(1_700_000_000 * 1_000_000_000), "2023-11-14");
        assert_eq!(date(951_782_400 * 1_000_000_000), "2000-02-29");
        assert_eq!(human(999), "999 B");
        assert_eq!(human(1_500_000), "1.5 MB");
        assert_eq!(quote("a,b"), "\"a,b\"");
        assert_eq!(quote("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(quote("plain"), "plain");
    }

    #[test]
    fn csv_lists_folders_and_big_files_and_suggestions_find_places() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("proj/node_modules/pkg")).unwrap();
        std::fs::create_dir_all(root.join(".cache/thing")).unwrap();
        std::fs::create_dir_all(root.join("Library/Caches/thing")).unwrap();
        std::fs::write(
            root.join("proj/node_modules/pkg/big.js"),
            vec![1u8; 30_000_000],
        )
        .unwrap();
        std::fs::write(root.join(".cache/thing/blob"), vec![2u8; 25_000_000]).unwrap();
        std::fs::write(
            root.join("Library/Caches/thing/blob"),
            vec![2u8; 25_000_000],
        )
        .unwrap();
        std::fs::write(root.join("small, \"odd\".txt"), b"x").unwrap();
        let tree = scan_core::scan(root, &Default::default(), &scan_core::Progress::new()).unwrap();

        let mut buf = Vec::new();
        let rows = write_csv(&tree, 0, &mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert!(text.starts_with("\u{feff}Path,Type,"));
        assert!(text.contains("big.js"));
        assert!(!text.contains("odd")); // Files under 1 MB are left out.
        assert_eq!(rows, text.lines().count() - 1);

        let found = suggestions(&tree, Some(root));
        let keys: Vec<&str> = found.iter().map(|s| s.key).collect();
        assert!(keys.contains(&"node_modules"), "{keys:?}");
        #[cfg(not(windows))] // Windows has no "caches" suggestion.
        assert!(keys.contains(&"caches"), "{keys:?}");
        let nm = found.iter().find(|s| s.key == "node_modules").unwrap();
        assert_eq!(nm.count, 1);
        assert!(nm.size >= 30_000_000);
        assert!(!nm.preselect, "node_modules needs a review");
    }

    fn put(root: &Path, rel: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"data").unwrap();
    }

    fn scan(root: &Path) -> Tree {
        scan_core::scan(root, &Default::default(), &scan_core::Progress::new()).unwrap()
    }

    fn find<'a>(found: &'a [Suggestion], key: &str) -> &'a Suggestion {
        let keys: Vec<&str> = found.iter().map(|s| s.key).collect();
        found
            .iter()
            .find(|s| s.key == key)
            .unwrap_or_else(|| panic!("no {key} in {keys:?}"))
    }

    /// The items of a suggestion, as sorted paths below `root` with `/`.
    fn picked(tree: &Tree, root: &Path, s: &Suggestion) -> Vec<String> {
        let mut paths: Vec<String> = s
            .ids
            .iter()
            .map(|&id| {
                let path = tree.path_of(id);
                let rel = path.strip_prefix(root).unwrap();
                let parts: Vec<String> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                parts.join("/")
            })
            .collect();
        paths.sort();
        paths
    }

    #[test]
    fn app_caches_need_chromium_names_and_cache_needs_a_profile_next_to_it() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        put(home, "Data/Electron App/Cache/Cache_Data/f");
        put(home, "Data/Electron App/Code Cache/js/f");
        put(home, "Data/Electron App/Local Storage/leveldb/f");
        put(home, "Data/Browser/User Data/Default/GPUCache/f");
        put(home, "Data/Browser/User Data/Default/Preferences");
        put(home, "Data/Electron App/CachedData/f");
        put(home, "Data/Plain/Cache/f"); // "Cache" alone could be anything.
        put(home, "Data/Plain/CachedData/f"); // So could "CachedData".
        put(home, "Data/a/b/c/d/e/GPUCache/f"); // Deeper than any app keeps it.
        put(home, "Data/Bitwarden/Cache/f"); // Password manager.
        put(home, "Data/Bitwarden/Code Cache/f");
        put(home, "Data/Bitwarden/GPUCache/f");
        let tree = scan(home);
        let places = [safe("app_caches", "Data")
            .rule(Rule::NamedUnder(CHROMIUM_CACHES, APP_CACHE_DEPTH))
            .close_app()];
        let found = collect(&tree, Some(home), &places, 0);
        assert_eq!(found.len(), 1);
        let s = &found[0];
        assert!(s.close_app && s.preselect && s.safety == Safety::Safe);
        assert_eq!(
            picked(&tree, home, s),
            [
                "Data/Browser/User Data/Default/GPUCache",
                "Data/Electron App/Cache",
                "Data/Electron App/CachedData",
                "Data/Electron App/Code Cache",
            ]
        );
    }

    #[test]
    fn flatpak_caches_are_the_cache_folder_of_each_app() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        put(home, ".var/app/org.example.App/cache/f");
        put(home, ".var/app/org.example.App/data/f");
        put(home, ".var/app/org.keepassxc.KeePassXC/cache/f");
        put(home, ".var/app/cache/f");
        let tree = scan(home);
        let places = [safe("flatpak_caches", ".var/app").rule(Rule::InEachChild("cache"))];
        let found = collect(&tree, Some(home), &places, 0);
        assert_eq!(
            picked(&tree, home, find(&found, "flatpak_caches")),
            [".var/app/org.example.App/cache"]
        );
    }

    #[test]
    fn go_cache_leaves_the_read_only_modules_to_go_clean() {
        // Go makes the unpacked modules read-only, so the Trash could not be
        // emptied afterwards. Only the downloaded archives are suggested.
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        put(home, "go/pkg/mod/golang.org/x/text@v0.45.0/go.mod");
        put(
            home,
            "go/pkg/mod/cache/download/golang.org/x/text/@v/v0.45.0.zip",
        );
        put(
            home,
            "go/pkg/mod/cache/download/sumdb/sum.golang.org/lookup",
        );
        let tree = scan(home);
        let found = collect(&tree, Some(home), places(), 0);
        let go = find(&found, "go_cache");
        assert!(go.preselect);
        assert_eq!(
            picked(&tree, home, go),
            [
                "go/pkg/mod/cache/download/golang.org",
                "go/pkg/mod/cache/download/sumdb",
            ]
        );
    }

    #[test]
    fn protected_places_are_never_suggested_not_even_partly() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        for rel in [
            "Library/Mail/V10/GPUCache/f",
            "Library/Keychains/GPUCache/f",
            "Library/Mobile Documents/com~apple~CloudDocs/GPUCache/f",
            "Library/Containers/com.apple.mail/Data/GPUCache/f",
            "Library/Containers/com.apple.mail/Data/Library/Mail Downloads/attachment.pdf",
            "Library/Photos Library.photoslibrary/GPUCache/f",
            "Library/Application Support/1Password/GPUCache/f",
            "Library/Application Support/Some App/GPUCache/f",
            "Library/Other/f",
            "Pictures/Photos Library.photoslibrary/originals/f",
            "Documents/vault.kdbx",
            "AppData/Roaming/Microsoft/Protect/f",
            "AppData/Roaming/Some App/f",
        ] {
            put(home, rel);
        }
        let tree = scan(home);
        let places = [
            safe("app_caches", "Library").rule(Rule::NamedUnder(CHROMIUM_CACHES, 6)),
            safe("library", "Library"),
            safe("home", ""),
            review(
                "mail_downloads",
                "Library/Containers/com.apple.mail/Data/Library/Mail Downloads",
            ),
            safe("mail", "Library/Containers/com.apple.mail/Data"),
            safe("photos", "Pictures/Photos Library.photoslibrary"),
            safe("protect", "AppData/Roaming/Microsoft"),
            safe("roaming", "AppData/Roaming"),
        ];
        let found = collect(&tree, Some(home), &places, 0);
        let keys: Vec<&str> = found.iter().map(|s| s.key).collect();
        assert_eq!(keys.len(), 4, "{keys:?}");
        assert_eq!(
            picked(&tree, home, find(&found, "app_caches")),
            ["Library/Application Support/Some App/GPUCache"]
        );
        assert_eq!(
            picked(&tree, home, find(&found, "library")),
            ["Library/Other"]
        );
        assert_eq!(
            picked(&tree, home, find(&found, "mail_downloads")),
            ["Library/Containers/com.apple.mail/Data/Library/Mail Downloads/attachment.pdf"]
        );
        // Not "Microsoft": the Windows data protection keys are inside it.
        assert_eq!(
            picked(&tree, home, find(&found, "roaming")),
            ["AppData/Roaming/Some App"]
        );
    }

    #[test]
    fn build_output_and_venvs_need_their_marker_file() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        for rel in [
            "code/rusty/Cargo.toml",
            "code/rusty/target/debug/app",
            "code/loose/target/f", // No Cargo.toml: could be anything.
            "code/javaish/pom.xml",
            "code/javaish/target/app.jar",
            "code/android/app/build.gradle.kts",
            "code/android/app/build/out",
            "code/site/build/index.html", // No Gradle file.
            "code/py/.venv/pyvenv.cfg",
            "code/py/.venv/lib/f",
            "code/py/env/notes.txt", // Not a virtual environment.
            "code/web/node_modules/pkg/index.js",
            "code/web/node_modules/pkg/node_modules/dep/index.js",
            ".vscode/extensions/ext/node_modules/x/index.js", // A tool's own install.
            "Library/Application Support/App/node_modules/x/index.js",
            "Tool.app/Contents/Resources/node_modules/x/index.js",
        ] {
            put(home, rel);
        }
        let places = [NODE_MODULES, BUILD_TARGET, BUILD_GRADLE, PYTHON_VENV];
        let tree = scan(home);
        let found = collect(&tree, Some(home), &places, 0);
        assert_eq!(
            picked(&tree, home, find(&found, "build_output")),
            [
                "code/android/app/build",
                "code/javaish/target",
                "code/rusty/target"
            ]
        );
        assert_eq!(
            picked(&tree, home, find(&found, "python_venv")),
            ["code/py/.venv"]
        );
        let nm = find(&found, "node_modules");
        assert_eq!(picked(&tree, home, nm), ["code/web/node_modules"]);
        assert!(!nm.preselect && nm.safety == Safety::Review);
        assert!(!find(&found, "python_venv").preselect);
        assert!(find(&found, "build_output").preselect);

        // A scan of a folder inside the home folder finds them too...
        let sub = scan(&home.join("code"));
        let found = collect(&sub, Some(home), &places, 0);
        assert_eq!(find(&found, "node_modules").count, 1);
        // ...but not one of app data.
        let sub = scan(&home.join("Library"));
        assert!(collect(&sub, Some(home), &places, 0).is_empty());
    }

    #[test]
    fn nothing_outside_the_home_folder_is_suggested() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        put(root, "home/me/proj/node_modules/x/f");
        put(root, "elsewhere/proj/node_modules/x/f");
        put(root, "elsewhere/Caches/f");
        put(root, "sys/journal/f");
        let home = root.join("home/me");
        let leak =
            |p: PathBuf| -> &'static str { Box::leak(p.display().to_string().into_boxed_str()) };
        let places = [
            NODE_MODULES,
            safe("absolute", leak(root.join("elsewhere/Caches"))),
            info("journal", leak(root.join("sys/journal"))),
        ];
        let tree = scan(root);
        let found = collect(&tree, Some(&home), &places, 0);
        assert_eq!(
            picked(&tree, root, find(&found, "node_modules")),
            ["home/me/proj/node_modules"]
        );
        for key in ["absolute", "journal"] {
            let s = find(&found, key);
            assert!(s.info && s.ids.is_empty() && !s.preselect, "{key}");
            assert_eq!(s.safety, Safety::Info);
            assert!(s.focus.is_some());
        }
        // Without a home folder only information is left.
        let found = collect(&tree, None, &places, 0);
        assert!(found.iter().all(|s| s.ids.is_empty()));
    }

    #[test]
    fn protection_rules() {
        let rel = |p: &str| -> Vec<String> {
            p.split('/')
                .filter(|s| !s.is_empty())
                .map(str::to_lowercase)
                .collect()
        };
        for ok in [
            "Library/Caches/com.example.app",
            "Library/Containers/com.apple.mail/Data/Library/Mail Downloads/a.pdf",
            "AppData/Local/Temp/x",
            "Downloads/setup.dmg",
        ] {
            assert!(allowed(&rel(ok)), "{ok}");
        }
        for no in [
            "",
            "Library",
            "Library/Application Support",
            "Library/Containers",
            "AppData",
            "AppData/Local",
            "AppData/Roaming",
            "Library/Mail/V10",
            "Library/Containers/com.apple.mail/Data/Library/Mail Downloads",
            "Library/Containers/com.apple.mail/Data/Library/Mail",
            "Library/Keychains/login.keychain-db",
            "Library/Mobile Documents/com~apple~CloudDocs/a.txt",
            "Pictures/Photos Library.photoslibrary",
            "Library/Caches/com.bitwarden.desktop",
            "Library/Application Support/1Password",
            "AppData/Roaming/KeePass",
            "AppData/Roaming/Microsoft",
            "AppData/Roaming/Microsoft/Protect/S-1-5",
            ".ssh",
            ".local/share/keyrings",
            "Documents/passwords.kdbx",
        ] {
            assert!(!allowed(&rel(no)), "{no}");
        }
    }

    #[test]
    fn rule_lists_are_consistent_documented_and_translated() {
        let doc = include_str!("../../docs/cleanup-rules.md");
        let i18n = include_str!("../../ui/js/i18n.js");
        for (os, list) in [
            ("macOS", MAC_PLACES),
            ("Windows", WINDOWS_PLACES),
            ("Linux", LINUX_PLACES),
        ] {
            for p in list {
                let what = format!("{os}: {} {}", p.key, p.path);
                if is_absolute(p.path) {
                    assert_eq!(p.safety, Safety::Info, "{what}: outside the home folder");
                }
                assert_eq!(
                    matches!(p.rule, Rule::Info),
                    p.safety == Safety::Info,
                    "{what}"
                );
                assert!(
                    list.iter().all(|q| q.key != p.key || q.safety == p.safety),
                    "{what}: one safety level per key"
                );
                let pattern = match p.rule {
                    Rule::Named(name) | Rule::NamedWithMarker(name, _) => name,
                    Rule::NamedContaining(names, _) => names[0],
                    _ => p.path,
                };
                let row = doc.lines().find(|l| {
                    l.starts_with('|')
                        && l.contains(os)
                        && l.contains(&format!("`{}`", p.key))
                        && l.contains(&format!("`{pattern}`"))
                });
                let row = row.unwrap_or_else(|| panic!("{what}: missing in docs/cleanup-rules.md"));
                let level = match p.safety {
                    Safety::Safe => "| safe |",
                    Safety::Review => "| review |",
                    Safety::Info => "| info |",
                };
                assert!(row.contains(level), "{what}: safety level in the docs");
                assert!(row.contains("https://"), "{what}: documentation link");
                for suffix in ["", "_d", "_why"] {
                    let k = format!(" s_{}{suffix}:", p.key);
                    assert_eq!(i18n.matches(&k).count(), 2, "{k} in English and Dutch");
                }
            }
        }
    }
}
