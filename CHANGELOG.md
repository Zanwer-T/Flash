# Changelog

All notable changes will be documented in this file, the format for which is based on [Keep a Changelog](https://keepachangelog.com/). Higher level changes are tracked in the [AppStream](https://gitlab.gnome.org/cheywood/buffer/-/blob/main/data/org.gnome.gitlab.cheywood.Buffer.metainfo.xml.in.in).

## [2026.2] - 2026-12-06

### Added

- Greek translation by Hazel L (@hazelcore)

### Changed

- Cornish translation translation update by Flynn Peck (@flynn_p)
- Switch to blueprint UI files
- Switch to v51 SDK
- Translations to Hosted Weblate

### Fixed

- Invalid spelling mistakes for contractions on some systems due to bug in libspelling patch (#18)


## [2026.1] - 2026-03-03

### Added

- Cornish translation translation by Flynn Peck (@flynn_p)


## [0.10.2] - 2025-09-16

### Added

- Log available spelling languages when preferred is not found


## [0.10.1] - 2025-06-18

### Added 

- Russian translation by David Sultaniiazov (@x1z53)

### Fixed

- Crash resulting from spell checking having no language (#11)
- `--debug-session` CLI argument (#12)


## [0.10.0] - 2025-04-25

### Changed

- Switch codebase to Rust
- German translation update by Jürgen Benvenuti (@gastornis)
- Norwegian Bokmål translation update by Sunniva Løvstad (@turtlegarden)


## [0.9.10] - 2025-03-20

### Changed

- Update to GNOME platform v48
- Code quality improvements via mypy linting


## [0.9.9] - 2025-02-24

### Added

- Help text for moving the window
- Flatpak: Patch libspelling to remove false positives for contractions in English

### Changed

- Switch to target Python v3.11+
- Brazilian Portuguese translation update by Filipe Motta (@Tuba2)
- German translation update by Jürgen Benvenuti (@gastornis)
- Italian translation update by Sebastiano D'Angelo (@nostalgickitsune)


## [0.9.8] - 2025-02-07

### Added

- Italian translation by Sebastiano D'Angelo (@nostalgickitsune)


## [0.9.7] - 2024-10-15

### Added

- Brazilian Portuguese translation by Filipe Motta (@Tuba2)
- Norwegian Bokmål translation by Sunniva Løvstad (@turtlegarden)

### Changed

- German translation update by Jürgen Benvenuti (@gastornis)

### Fixed

- Spell checking


## [0.9.6] - 2024-09-18

### Added

- Margin maintained below cursor when appending at bottom of window
- `F10` menu shortcut

### Changed

- Switch to v47 SDK
- Switch to target Python v3.9+
- Update CSS for GTK v4.16 variables and deprecations
- Tweak strings for capitalisation consistency
- German translation update by Jürgen Benvenuti (@gastornis)

### Fixed

- `ESC` not closing preferences


## [0.9.5] - 2024-08-08

### Fixed

- `Ctrl + F` not refocusing the search entry while searching
- Poor interaction editing while searching


## [0.9.4] - 2024-08-05

### Added

- Improved visual separation between the buttons and text for small windows (#6)


## [0.9.3] - 2024-08-04

### Added

- Improved visual separation between the buttons and text for small windows
- Translator comments to AppStream screenshot captions by Rafael Fontenelle (@rafaelff)

### Fixed

- Window not having a minimum width by Vlad Krupinski (@mrvladus)
- Right clicking impacting the selection (#5)
- Creating a buffer with clipboard contents (from CLI)


## [0.9.2] - 2024-08-03

### Added

- The ability to drag the window via the button area
- German translation by Jürgen Benvenuti (@gastornis)


## [0.9.1] - 2024-04-19

### Added

- Handling of `SIGINT` and `SIGTERM` signals so that when received the (optional) emergency saves are
  created before closing
- Ability to show line numbers
- `Ctrl + Shift + L` shortcut to toggle line length limit

### Changed

- Reduce minimum margin for thin windows
- Tweak preferences help text

### Fixed

- `ESC` not closing preferences
- Line length limit auto-disabling when reaching maximum not accounting for margins
- Jumps in margin values


## [0.9.0] - 2024-04-09

### Added

- Initial release
