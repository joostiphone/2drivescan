# Cleanup rules and where they come from

2DriveScan's cleanup suggestions (`src-tauri/src/cleanup.rs`) are a clean-room
implementation: every rule below is based on the vendor's or tool's own
documentation, or on general knowledge of a well-known location where no
document says it outright (marked *general knowledge*, with the closest
vendor document). No other cleaner's rules or code were used.

A test (`rule_lists_are_consistent_documented_and_translated`) checks that every
rule in the code has a row here with its safety level and a link, and that its
texts exist in English and Dutch.

## How suggestions stay safe

- Suggestions come only from the scan that is open; nothing extra is read from disk.
- Nothing outside the home folder is ever suggested. Places that need admin rights
  or belong to the system are shown as **info** only, without anything to collect.
- Every item passes one central check, whichever rule found it. Never suggested,
  not even partly (and no folder that holds them):
  Photos libraries (`*.photoslibrary`); Mail data (`Library/Mail`, the Mail container
  except `Mail Downloads`); keychains (`Library/Keychains`, `*.keychain`, `*.keychain-db`);
  iCloud Drive (`Library/Mobile Documents`); Messages (`Library/Messages`); `.ssh`;
  Windows credentials and data protection keys (`AppData/Roaming/Microsoft/Protect`,
  `…/Credentials`, `AppData/Local/Microsoft/Vault`); password managers and key stores
  (folders whose name matches a list of password-manager and keyring names in
  `SENSITIVE_NAME_PARTS`, and password databases such as `*.kdbx`).
- Never suggested as a whole: the home folder, `Library`, `Library/Containers`,
  `Library/Group Containers`, `Library/Application Support`, `AppData` and its
  `Local`, `LocalLow` and `Roaming` folders, `.config`, `.local` and `.local/share`.
- Project folders (`node_modules`, build output, virtual environments) are only
  searched for outside app data (`Library`, `AppData`, `Applications`), app bundles
  and hidden folders, where tools keep their own installs.
- Browser profiles are left alone: only their cache folders are suggested.
- Removal always goes to the Trash or Recycle Bin. Files that are in use may fail to
  move; that is reported per item and the rest continues.

## Safety levels

| Level | Meaning | In the app |
| --- | --- | --- |
| safe | Rebuilt or downloaded again automatically when needed. | Preselected; shows why it is safe. |
| review | Removing it loses something. | Not preselected; shows what you lose. |
| info | Needs admin rights, another app, or belongs to the system. | Shown with its size; nothing to collect. |

## Rule types

| Rule | Meaning |
| --- | --- |
| contents | Everything inside the folder; the folder itself stays. |
| named | Project folders with this name below the home folder (outermost only). |
| named + marker | Folders with this name whose parent folder holds a marker file. Never a bare generic name. |
| named, containing | Folders with one of these names that hold a marker file. |
| named under | Folders with one of these names at most 5 levels below the place. `Cache` and `CachedData` only count next to a Chromium sibling (`Code Cache`, `GPUCache`, `Local Storage`, `Session Storage`, `IndexedDB`, `blob_storage` or `Service Worker`). |
| in each child | The named folder inside each folder of the place. |
| old files | Files not modified for 90 days. |
| info | Shown for information only. |

## Rules

Places are relative to the home folder unless they are absolute.

| OS | Key | Place / pattern | Rule | Safety | Based on |
| --- | --- | --- | --- | --- | --- |
| macOS | `caches` | `Library/Caches` | contents | safe | [Apple: File System Programming Guide, Library directory details](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) ("Contains cached data that can be regenerated as needed") |
| macOS | `logs` | `Library/Logs` | contents | review | [Apple: File System Programming Guide, Library directory details](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) ("Contains log files") |
| macOS | `xcode_derived` | `Library/Developer/Xcode/DerivedData` | contents | safe | General knowledge: Xcode's default build location (Xcode › Settings › Locations); see [Apple: Xcode](https://developer.apple.com/documentation/xcode) |
| macOS | `xcode_archives` | `Library/Developer/Xcode/Archives` | contents | review | General knowledge: archives shown in Xcode's Organizer; see [Apple: Xcode](https://developer.apple.com/documentation/xcode) |
| macOS | `xcode_device_support` | `Library/Developer/Xcode/iOS DeviceSupport` | contents | review | General knowledge: debug symbols Xcode copies from a connected device; see [Apple: Running your app on a device](https://developer.apple.com/documentation/xcode/running-your-app-in-simulator-or-on-a-device) |
| macOS | `xcode_device_support` | `Library/Developer/Xcode/watchOS DeviceSupport` | contents | review | As above: [Apple: Running your app on a device](https://developer.apple.com/documentation/xcode/running-your-app-in-simulator-or-on-a-device) |
| macOS | `xcode_device_support` | `Library/Developer/Xcode/tvOS DeviceSupport` | contents | review | As above: [Apple: Running your app on a device](https://developer.apple.com/documentation/xcode/running-your-app-in-simulator-or-on-a-device) |
| macOS | `simulator_caches` | `Library/Developer/CoreSimulator/Caches` | contents | safe | General knowledge: Simulator's own caches; see [Apple: Running your app in Simulator](https://developer.apple.com/documentation/xcode/running-your-app-in-simulator-or-on-a-device) |
| macOS | `ipsw` | `Library/iTunes/iPhone Software Updates` | contents | safe | General knowledge: software updates (`.ipsw`) Finder downloads to update or restore a device; it downloads them again when needed. See [Apple: File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) |
| macOS | `ipsw` | `Library/iTunes/iPad Software Updates` | contents | safe | As above: [Apple: File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) |
| macOS | `mail_downloads` | `Library/Containers/com.apple.mail/Data/Library/Mail Downloads` | contents | review | General knowledge: attachments opened from Mail; the messages keep the originals. The rest of Mail's data is protected. See [Apple: File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) ("Mail: Contains the user's mailboxes") |
| macOS | `mail_downloads` | `Library/Mail Downloads` | contents | review | As above (older macOS): [Apple: File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) |
| macOS | `ios_backups` | `Library/Application Support/MobileSync/Backup` | contents | review | [Apple Support 108809: Locate backups of your iPhone, iPad and iPod touch](https://support.apple.com/en-us/108809) |
| macOS, Linux | `npm_cache` | `.npm/_cacache` | contents | safe | [npm: folders](https://docs.npmjs.com/cli/v10/configuring-npm/folders) ("Cache files are stored in ~/.npm on Posix"), [npm cache](https://docs.npmjs.com/cli/v10/commands/npm-cache) |
| Windows | `npm_cache` | `AppData/Local/npm-cache` | contents | safe | [npm: folders](https://docs.npmjs.com/cli/v10/configuring-npm/folders) ("or %LocalAppData%/npm-cache on Windows") |
| macOS | `pnpm_store` | `Library/pnpm/store` | contents | safe | [pnpm: storeDir](https://pnpm.io/settings/store) ("On macOS: ~/Library/pnpm/store") |
| Windows | `pnpm_store` | `AppData/Local/pnpm/store` | contents | safe | [pnpm: storeDir](https://pnpm.io/settings/store) ("On Windows: ~/AppData/Local/pnpm/store") |
| Linux | `pnpm_store` | `.local/share/pnpm/store` | contents | safe | [pnpm: storeDir](https://pnpm.io/settings/store) ("On Linux: ~/.local/share/pnpm/store") |
| macOS, Windows, Linux | `yarn_cache` | `.yarn/berry/cache` | contents | safe | [Yarn: yarnrc, globalFolder and enableGlobalCache](https://yarnpkg.com/configuration/yarnrc) (`${HOME}/.yarn/berry`) |
| Windows | `yarn_cache` | `AppData/Local/Yarn/Cache` | contents | safe | General knowledge: Yarn 1's cache on Windows (`yarn cache dir` prints it); see [Yarn 1: yarn cache](https://classic.yarnpkg.com/en/docs/cli/cache) |
| Windows | `pip_cache` | `AppData/Local/pip/Cache` | contents | safe | [pip: Caching](https://pip.pypa.io/en/stable/topics/caching/) (macOS and Linux: inside `caches`) |
| macOS, Windows, Linux | `gradle_cache` | `.gradle/caches` | contents | safe | [Gradle: Gradle directories](https://docs.gradle.org/current/userguide/directory_layout.html) |
| macOS, Windows, Linux | `gradle_wrapper` | `.gradle/wrapper/dists` | contents | safe | [Gradle: Gradle directories](https://docs.gradle.org/current/userguide/directory_layout.html) (distributions downloaded by the Gradle Wrapper) |
| macOS, Windows, Linux | `maven_repo` | `.m2/repository` | contents | review | [Maven: Settings reference, localRepository](https://maven.apache.org/settings.html) (`${user.home}/.m2/repository`). Review: it can hold artifacts installed locally that no remote repository has. |
| macOS, Windows, Linux | `cargo_cache` | `.cargo/registry/cache` | contents | safe | [Cargo: Cargo Home](https://doc.rust-lang.org/cargo/guide/cargo-home.html) |
| macOS, Windows, Linux | `cargo_cache` | `.cargo/registry/src` | contents | safe | [Cargo: Cargo Home](https://doc.rust-lang.org/cargo/guide/cargo-home.html) (sources unpacked from the cache) |
| macOS, Windows, Linux | `go_cache` | `go/pkg/mod/cache/download` | contents | safe | [Go Modules Reference: module cache](https://go.dev/ref/mod) ("The go command caches most content it downloads from module proxies in its module cache in $GOPATH/pkg/mod/cache/download"), [go command: GOPATH](https://pkg.go.dev/cmd/go) (defaults to `$HOME/go`, `%USERPROFILE%\go`). Only the downloaded archives: Go makes the unpacked modules next to them read-only ("this causes commands like rm -r to fail"), so the Trash could not be emptied; the text points to `go clean -modcache` for those. |
| Windows | `go_cache` | `AppData/Local/go-build` | contents | safe | [go command: GOCACHE](https://pkg.go.dev/cmd/go) (`go-build` in the user cache directory; macOS and Linux: inside `caches`) |
| macOS, Windows, Linux | `nuget_cache` | `.nuget/packages` | contents | safe | [NuGet: global packages and cache folders](https://learn.microsoft.com/en-us/nuget/consume-packages/managing-the-global-packages-and-cache-folders) |
| macOS, Linux | `nuget_cache` | `.local/share/NuGet/v3-cache` | contents | safe | [NuGet: global packages and cache folders](https://learn.microsoft.com/en-us/nuget/consume-packages/managing-the-global-packages-and-cache-folders) (http-cache) |
| Windows | `nuget_cache` | `AppData/Local/NuGet/v3-cache` | contents | safe | [NuGet: global packages and cache folders](https://learn.microsoft.com/en-us/nuget/consume-packages/managing-the-global-packages-and-cache-folders) (http-cache) |
| macOS | `app_caches` | `Library/Application Support` → `Cache`, `Code Cache`, `GPUCache`, `CachedData` | named under | safe | [Electron: app.getPath, userData and sessionData](https://www.electronjs.org/docs/latest/api/app) ("Chromium's own subdirectories (such as Cache, GPUCache, and Local Storage)"), [Chromium: User Data Directory](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/user_data_dir.md). `CachedData` is general knowledge (VS Code and editors built on it). Close the app first. |
| Windows | `app_caches` | `AppData/Local` → `Cache`, `Code Cache`, `GPUCache`, `CachedData` | named under | safe | [Chromium: User Data Directory](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/user_data_dir.md) ("On Windows … the user cache dir is the same as the profile dir"), [Electron: app.getPath](https://www.electronjs.org/docs/latest/api/app). `CachedData` is general knowledge (VS Code and editors built on it). Close the app first. |
| Windows | `app_caches` | `AppData/Roaming` → `Cache`, `Code Cache`, `GPUCache`, `CachedData` | named under | safe | [Electron: app.getPath, userData](https://www.electronjs.org/docs/latest/api/app) (`%APPDATA%`). `CachedData` is general knowledge (VS Code and editors built on it). Close the app first. |
| Linux | `app_caches` | `.config` → `Cache`, `Code Cache`, `GPUCache`, `CachedData` | named under | safe | [Electron: app.getPath, userData](https://www.electronjs.org/docs/latest/api/app) (`$XDG_CONFIG_HOME` or `~/.config`), [Chromium: User Data Directory](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/user_data_dir.md). `CachedData` is general knowledge (VS Code and editors built on it). Close the app first. |
| macOS, Windows, Linux | `node_modules` | `node_modules` | named | review | [npm: folders](https://docs.npmjs.com/cli/v10/configuring-npm/folders) (local installs go in `./node_modules`; `npm install` restores them) |
| macOS, Windows, Linux | `build_output` | `target` next to `Cargo.toml` | named + marker | safe | [Cargo: Build cache](https://doc.rust-lang.org/cargo/guide/build-cache.html) |
| macOS, Windows, Linux | `build_output` | `target` next to `pom.xml` | named + marker | safe | [Maven: Standard Directory Layout](https://maven.apache.org/guides/introduction/introduction-to-the-standard-directory-layout.html) ("The target directory is used to house all output of the build") |
| macOS, Windows, Linux | `build_output` | `build` next to `build.gradle` or `build.gradle.kts` | named + marker | safe | [Gradle: Gradle directories](https://docs.gradle.org/current/userguide/directory_layout.html) ("The build directory of this project into which Gradle generates all build artifacts") |
| macOS, Windows, Linux | `python_venv` | `.venv`, `venv` or `env` holding `pyvenv.cfg` | named, containing | review | [Python: venv](https://docs.python.org/3/library/venv.html) ("places a pyvenv.cfg file in it") |
| macOS, Windows, Linux | `old_downloads` | `Downloads` | old files | review | The user's own Downloads folder ([Apple: File System Basics](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileSystemOverview/FileSystemOverview.html), [Windows: KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)) |
| Windows | `temp` | `AppData/Local/Temp` | contents | safe | [Windows: GetTempPath2](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-gettemppath2w), [Storage Sense](https://learn.microsoft.com/en-us/windows/configuration/storage/storage-sense) ("deleting unnecessary files—like temporary files") |
| Windows | `inet_cache` | `AppData/Local/Microsoft/Windows/INetCache` | contents | safe | [Microsoft: Outlook could not create the work file](https://learn.microsoft.com/en-us/troubleshoot/outlook/performance/outlook-could-not-create-the-work-file-error-when-starting) (`%USERPROFILE%\AppData\Local\Microsoft\Windows\INetCache`), [KNOWNFOLDERID: FOLDERID_InternetCache](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid) |
| Windows | `shader_cache` | `AppData/Local/D3DSCache` | contents | safe | [Direct3D 12: D3D12_SHADER_CACHE_FLAGS](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_shader_cache_flags) ("caches are stored in temporary storage, and can be cleared by disk cleanup"); the folder name is general knowledge. Close games first. |
| Windows | `shader_cache` | `AppData/Local/NVIDIA/DXCache` | contents | safe | General knowledge: NVIDIA driver shader cache, rebuilt by the driver; see [Direct3D 12: D3D12_SHADER_CACHE_FLAGS](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_shader_cache_flags) |
| Windows | `shader_cache` | `AppData/Local/NVIDIA/GLCache` | contents | safe | General knowledge: NVIDIA OpenGL shader cache; see [Direct3D 12: D3D12_SHADER_CACHE_FLAGS](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_shader_cache_flags) |
| Windows | `shader_cache` | `AppData/Local/AMD/DxCache` | contents | safe | General knowledge: AMD driver shader cache; see [Direct3D 12: D3D12_SHADER_CACHE_FLAGS](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_shader_cache_flags) |
| Windows | `shader_cache` | `AppData/Local/AMD/GLCache` | contents | safe | General knowledge: AMD OpenGL shader cache; see [Direct3D 12: D3D12_SHADER_CACHE_FLAGS](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_shader_cache_flags) |
| Windows | `shader_cache` | `AppData/Local/AMD/VkCache` | contents | safe | General knowledge: AMD Vulkan shader cache; see [Direct3D 12: D3D12_SHADER_CACHE_FLAGS](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_shader_cache_flags) |
| Windows | `crash_dumps` | `AppData/Local/CrashDumps` | contents | review | [Windows Error Reporting: Collecting User-Mode Dumps](https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps) (`%LOCALAPPDATA%\CrashDumps`) |
| Windows | `wer_reports` | `AppData/Local/Microsoft/Windows/WER/ReportArchive` | contents | review | [WER Settings](https://learn.microsoft.com/en-us/windows/win32/wer/wer-settings) (the user's report queue and archive), [Troubleshooting with WER reports](https://learn.microsoft.com/en-us/windows-server/failover-clustering/troubleshooting-using-wer-reports) (folder names); the per-user location is general knowledge |
| Windows | `wer_reports` | `AppData/Local/Microsoft/Windows/WER/ReportQueue` | contents | review | As above: [WER Settings](https://learn.microsoft.com/en-us/windows/win32/wer/wer-settings) |
| Windows | `trash` | `C:/$Recycle.Bin` | info | info | [Storage Sense](https://learn.microsoft.com/en-us/windows/configuration/storage/storage-sense) (items in the recycle bin); emptied from Explorer |
| Windows | `windows_update` | `C:/Windows/SoftwareDistribution/Download` | info | info | [Microsoft: Windows Update troubleshooting resources](https://learn.microsoft.com/en-us/troubleshoot/windows-client/installing-updates-features-roles/additional-resources-for-windows-update) (`%Systemroot%\SoftwareDistribution\Download`). Needs admin rights; use Disk Cleanup. |
| Windows | `windows_temp` | `C:/Windows/Temp` | info | info | [Windows Search: folder exclusions](https://learn.microsoft.com/en-us/windows/win32/search/-search-3x-wds-included-in-index) ("Windows temp data on the system drive"). Needs admin rights; use Disk Cleanup. |
| Windows | `wer_system` | `C:/ProgramData/Microsoft/Windows/WER` | info | info | [Troubleshooting with WER reports](https://learn.microsoft.com/en-us/windows-server/failover-clustering/troubleshooting-using-wer-reports) (`%ProgramData%\Microsoft\Windows\WER`). Needs admin rights. |
| Windows | `docker_disk` | `AppData/Local/Docker/wsl` | info | info | [Docker Desktop: WSL 2 backend](https://docs.docker.com/desktop/features/wsl/) ("stores the data for the WSL 2 engine at C:\Users\[USERNAME]\AppData\Local\Docker\wsl"). Clean up from Docker. |
| macOS | `trash` | `.Trash` | info | info | General knowledge: the user's Trash; emptied from Finder. See [Apple: File System Basics](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileSystemOverview/FileSystemOverview.html) |
| macOS | `docker_disk` | `Library/Containers/com.docker.docker/Data/vms` | info | info | General knowledge: Docker Desktop's disk image; see [Docker Desktop settings: Disk image location](https://docs.docker.com/desktop/settings-and-maintenance/settings/). Clean up from Docker. |
| Linux | `caches` | `.cache` | contents | safe | [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/) (`$XDG_CACHE_HOME`, "non-essential (cached) data") |
| Linux | `flatpak_caches` | `.var/app` → `<app id>/cache` | in each child | safe | [Flatpak: Conventions](https://docs.flatpak.org/en/latest/conventions.html) (`XDG_CACHE_HOME` is `~/.var/app/<app-id>/cache`). Close the app first. |
| Linux | `trash` | `.local/share/Trash` | info | info | [freedesktop.org Trash specification](https://specifications.freedesktop.org/trash/latest/) (`$XDG_DATA_HOME/Trash`); emptied from the file manager |
| Linux | `journal` | `/var/log/journal` | info | info | [systemd-journald](https://www.freedesktop.org/software/systemd/man/latest/systemd-journald.service.html) ("stores log data either persistently below /var/log/journal"). Needs admin rights; use `journalctl --vacuum-size`. |
| Linux | `docker_disk` | `.docker/desktop/vms` | info | info | General knowledge: Docker Desktop's disk image; see [Docker Desktop settings: Disk image location](https://docs.docker.com/desktop/settings-and-maintenance/settings/). Clean up from Docker. |
