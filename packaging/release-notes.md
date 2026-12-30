**ictMail 0.44.0 in short**: new features, security fixes and many fixes.

- **Please update: this release fixes security problems**, the most serious in how signed mail is checked: words, HTML or files that nobody signed could be shown under somebody's Verified signature.
- Keep the mailbox on this computer encrypted, with a recovery key to write down (File › Info › Encryption; off unless you turn it on).
- Digitally sign and encrypt mail with S/MIME or OpenPGP, and read encrypted mail you receive. Print messages, the calendar, contacts and tasks, or save them as PDF.
- Preview: see calendars from a CalDAV server and contacts from a CardDAV server, such as iCloud, Fastmail or Nextcloud, on the desktop. Read-only for now.
- A Folders view with every folder, and the calendars, contacts and tasks of each account; Move and Copy show the folders as a tree.
- JMAP accounts in the desktop app — including accounts whose server stores every message encrypted, read with your key — and new mail arrives at once where the server offers it.
- Exchange server accounts: calendars, contacts kept in step both ways, the Online Archive and the organisation's Offline Address Book.
- Large mailboxes: the window stays smooth while Send/Receive runs.
- Spelling checked as you write, offline too; All Accounts shows every account's Inbox, Drafts, Sent Items, Deleted Items and Archive in one list.
- Type in the cells of a table while writing; the calendar shows your to-dos on the days they are due.
- On Windows, uninstalling from Settings › Apps opens a wizard that can also remove the mailbox and settings kept on this computer.
- This release carries everything from upstream MailCraft 0.15 through 0.19 and the work after it — 120 new features and 150 fixes, including fixes for 10 security advisories. The full notes are in [docs/release-notes-0.44.0.md](https://github.com/GITHUB_REPOSITORY/blob/v0.44.0/docs/release-notes-0.44.0.md).

ictMail for Windows, macOS, Linux, FreeBSD and the web. Every file is listed with its SHA-256 in `SHA256SUMS.txt`.

| Platform | File | |
|---|---|---|
| Windows 10/11 (x64, x86, ARM64) | `ictmail-<ver>-windows-<arch>.msi` | Installer for all users: Program Files\ictMail and the Start menu; offers ictMail for `mailto:` links and for `.eml`, `.ics` and `.vcf` files without taking them over (choose it in Settings › Default apps); uninstall from Installed apps. `ictmail-cli.exe` is installed next to the app. |
| | `ictmail-<ver>-windows-<arch>-portable.zip` | Portable: unzip anywhere and run `ictmail.exe`; includes `ictmail-cli.exe`. Registers nothing. |
| macOS 11+ (Apple silicon and Intel) | `ictmail-<ver>-macos-universal.dmg` | Drag ictMail to Applications. |
| | `ictmail-cli-<ver>-macos-universal.zip` | The command-line tool and MCP server alone. |
| Linux x86_64 and aarch64 (glibc 2.35+) | `ictmail-<ver>-linux-<arch>.AppImage` | `chmod +x` and run (if it does not start, add `--appimage-extract-and-run`). The `.zsync` next to it enables delta updates. |
| | `ictmail-<ver>-linux-<arch>.deb` / `.rpm` | `sudo apt install ./ictmail-*.deb` or `sudo dnf install ./ictmail-*.rpm`. |
| | `ictmail-<ver>-linux-<arch>.flatpak` | `flatpak install --user ictmail-*.flatpak` (the freedesktop runtime comes from Flathub). |
| | `ictmail-<ver>-linux-<arch>.tar.gz` | `bin/ictmail`, `bin/ictmail-cli`, the desktop entry, metainfo and icons under `share/`. |
| FreeBSD 15 (x86_64) | `ictmail-<ver>-freebsd-x86_64.tar.gz` | The two programs, the desktop entry and the icons. |
| Any modern browser | `ictmail-web-<ver>.tar.gz` | The app as a static site (WebAssembly). From a browser it reaches JMAP servers only, to read ([docs/jmap.md](https://github.com/GITHUB_REPOSITORY/blob/main/docs/jmap.md)): bring other mail in with File › Import. |

ictMail keeps your mailbox in its settings folder and saves as you go; one window per mailbox. With a Microsoft 365 or Outlook.com account you sign in on Microsoft's page, and the sign-in is kept by the system's credential store (Windows, macOS, and the Secret Service of GNOME Keyring or KWallet on Linux). What works, and how far each part is from Outlook, is in the [README](https://github.com/GITHUB_REPOSITORY#what-works-today) and in `docs/gaps.md`.

SmartScreen on Windows and Gatekeeper on macOS may ask before running a build whose signing certificate they do not know yet.
