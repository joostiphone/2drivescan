# Changelog

All notable changes to 2DriveScan. The website shows this file on its changelog page;
the Dutch version lives in `CHANGELOG.nl.md`.

## 0.6.0 – 2026-12-11

- **Cleanup suggestions say how safe they are.** **Safe** items are caches and build output that apps and tools
  make again; they are selected from the start and say why they are safe. **Review** items lose something, say
  what, and are never selected for you. **Info** items need admin rights or another app and only show their size.
  Select the suggestions you want and add them to the Collector in one go.
- **More places to clean up.** Cache folders of Chromium-based browsers and Electron apps (only the caches, never
  the profile), Rust, Maven and Gradle build output next to their project file, Python virtual environments, Xcode
  device support, iPhone and iPad software updates, Mail Downloads, and the pnpm, Yarn, pip, Maven, Gradle Wrapper,
  Go and NuGet caches. On Windows also temporary internet files, graphics shader caches and error reports; on Linux
  Flatpak app caches. Windows Update downloads, the Windows temp folder, the systemd journal and Docker disk images
  are shown as info.
- **Protected data stays out.** Photos libraries, Mail, keychains, iCloud Drive, password managers and whole
  app-data folders are never suggested, not even partly, and nothing outside your home folder is.
- **Files in use.** When items cannot be moved to the Trash, for example because an app still uses them, the rest
  is moved anyway and a list shows which items failed and why. They stay in the Collector.
- Every cleanup rule, with the documentation it is based on, is listed in
  [docs/cleanup-rules.md](https://github.com/joostiphone/2drivescan/blob/main/docs/cleanup-rules.md).

## 0.5.0 – 2026-11-08

- **What changed since the last scan.** 2DriveScan keeps the previous scan of each drive or folder and compares:
  the new **Changes** tab lists what grew, shrank or is new, and **Changes** colors the chart by it (red grew,
  turquoise shrank, pink new). Tooltips show the change too.
- **Duplicate files.** The **Duplicates** tab finds files with exactly the same contents below the open folder,
  comparing sizes, then the start and end, then the whole contents. Renamed copies are found as well; hard links
  are not counted as copies. Collect the extra copies of one group or all groups; the original stays.
- **Cleanup suggestions.** The **Clean up** tab lists places where space piles up: app caches, logs, Xcode build
  data and archives, simulator caches, iPhone and iPad backups, npm/Gradle/Cargo caches, `node_modules` folders,
  downloads not changed in 3 months, and the Trash. Add one to the Collector in a click; nothing is removed
  without your confirmation.
- **Treemap.** Switch the chart between the sunburst and a treemap (nested boxes), next to the color buttons or
  in Settings.
- **Age filter.** Largest files can be limited to files not changed in 3 months, 6 months, 1 or 2 years, and show
  when each file last changed.
- **Exclude folders.** Right-click a folder and choose **Exclude from scans**, or manage the list in Settings ›
  Scans. On a whole drive, excluded space counts as hidden space.
- **Export as CSV.** The new button next to the folder name saves its folders (and files of 1 MB or more) with
  sizes and dates as a CSV file.

Saved scans now include file dates, so the first scan after updating reads everything once.

## 0.4.0 – 2026-11-04

- **Settings.** A new settings window (the gear in the title bar, or Ctrl/⌘ + ,) with:
  - **Updates:** see which version you have, check for a new one, install it with one click, and switch the
    check at startup on or off.
  - **Theme** (system, light, dark) and **language** (system, English, Nederlands), applied right away.
  - **Sizes** in 1000- or 1024-based units, or automatic like your system.
  - **Chart:** color by folders or file types (remembered), 4 to 7 folder levels, and animations on or off.
  - **Saved scans:** see how much space they take and remove them.
  - **About:** links to the website, GitHub, the changelog and the bug and feature forms, and the keyboard
    shortcuts.
- The gear shows a dot when a new version is available.
- Fixed: primary buttons lost their color when you hovered over them, which made the text hard to read in
  light mode.

## 0.3.0 – 2026-11-04

- **Automatic updates.** 2DriveScan checks for a new version when it starts and installs it with one click
  ("Install and restart"), with a progress bar. Updates are signed; anything without a valid signature is
  refused. Works for every installer: macOS, Windows (setup.exe and .msi) and Linux (.deb, .rpm, AppImage).
- The start screen has **Check for updates** and a switch to turn the automatic check off.
- No updates are installed while a scan is running.

This version has to be installed by hand once; after that, 2DriveScan updates itself.

## 0.2.1 – 2026-11-03

- Fixed: a finished scan was saved as "unfinished" when some folders could not be read (normal on macOS
  without Full Disk Access), so the app returned to the start screen instead of showing the result. Use
  **Continue scan** once to finish it; the progress you already have is kept.

## 0.2.0 – 2026-11-03

Much faster scans, and you no longer have to start from zero.

- **Cloud files are no longer downloaded.** On macOS, scanning iCloud Drive and other cloud folders made the
  system download everything that was only in the cloud, which could make a scan take half an hour. Those
  folders are now skipped; files that are not downloaded take no disk space anyway.
- **Faster macOS scanner** that reads names, sizes and dates of many files per system call (`getattrlistbulk`).
- **Scans are saved.** The start screen shows when each drive was last scanned; open the result instantly.
- **Quick rescans.** A rescan only reads the folders that changed since the last scan and takes over the rest,
  usually seconds instead of minutes. Hold Alt/Option while clicking Rescan for a full scan.
- **Interrupted scans continue.** Cancel a scan or quit the app, and the next scan picks up where it stopped.

## 0.1.1 – 2026-11-03

- The macOS app is now signed with a Developer ID certificate and notarized by Apple, so it opens
  without security warnings.

## 0.1.0 – 2026-11-03

The first public release.

- **Interactive sunburst** of any drive or folder, with smooth animated zooming.
- **Fast parallel scanner** written in Rust that counts real on-disk sizes and handles hard links.
- **Hidden space**: used space that no file accounts for is shown as its own segment.
- **Side panel** with folder contents, the largest files, a file type breakdown and search.
- **Color by folder or by file type.**
- **Collector**: drag items in and move them to the Trash or Recycle Bin in one go.
- Light and dark mode, English and Dutch.
- Installers for macOS (universal), Windows (x64, ARM64) and Linux (deb, rpm, AppImage for x64 and ARM64).
