<div align="center">

# ictMail


<img src="assets/branding/ictmail-icon.png" width="96" alt="The ictMail icon: a blue envelope mark on a navy tile">


**A branded mail, calendar and contacts desktop app for ictMail mailboxes, built on [MailCraft](https://github.com/UCS-Care-Group/mailcraft).**

ictMail is developed by ictTech as the desktop client for [ictMail](https://ictmail.ca/ictmail-app/) business mailboxes: the same mail, calendar and contacts experience as SOGo webmail and ActiveSync on phones, without needing Microsoft 365 or Outlook. This repository is a downstream branding of MailCraft: `main` carries the ictMail branding and ictMail-specific integration, with upstream MailCraft reachable as the `upstream` remote.

[![Licence: MIT OR Apache-2.0](https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue)](#license)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20FreeBSD%20%7C%20web-lightgrey)](#platforms)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-orange?logo=rust)](https://www.rust-lang.org)

</div>

## What works today

- **Mail:** accounts, nested folders and favourites, a virtualised message list grouped by date (or sender, importance), sort, filters, conversations, pinning, a reading pane (right, bottom or off) whose text you can select and copy, flags with due dates, colour categories, importance, junk and archive, move and copy (or drag onto a folder), two-step delete with a question before anything is gone for good, Send / Receive › Work Offline, and how far back each account keeps its mail in full on this computer (older mail keeps its headers and preview and comes down again when opened), flag and delete on the row under the pointer, a click on a row's left edge to switch read and unread, a double-click to open a message in a window of its own, drag accounts into the order you want, undo and redo for all of it. All Accounts shows every account's Inbox, Drafts, Sent Items, Deleted Items and Archive in one list, and a Folders view shows every folder with the calendars, contacts and tasks of each account.
- **Search:** a query language in the search box: `budget from:ada has:attachment -draft after:2026-10-01 is:unread`, in one folder or every mailbox.
- **Writing:** new mail (also from a `mailto:` link clicked anywhere, once ictMail is your mail program), Reply, Reply All and Forward with the original quoted, attachments, drafts, signatures, recipients suggested as you type (contacts, then the people you have exchanged mail with), Check Names, importance. Rich text as you see it (bold, italic, underline, colour, fonts, lists eight levels deep, links, paragraphs aligned left, centred or right, tables whose cells you type in and add rows and columns to), sent as HTML with a plain-text part, and pasted HTML kept to what ictMail draws; replies and forwards carry the original below as it came. Signatures with a logo, one for new mail and one for replies, made from your details or written by hand, with the composer's own formatting buttons. Spelling is checked as you write — the system's dictionaries on Windows and macOS, a built-in US English one elsewhere — with F7 to walk it. Write several messages at once, each in a window of its own (Pop Out) or in the reading pane, with Find and Replace, Text Highlight Color, Format Painter, Insert › Symbol, Contact Card and Item, and Request a Read Receipt.
- **Rules:** conditions and exceptions (who it is from or to, words in the subject, the body or a header, attachments, importance, sensitivity, size, when it arrived, a category and more) and actions (move, copy, categorise, flag, clear the flag or the categories, mark read, importance, delete, a desktop alert), run on new mail or on demand; a Microsoft account's rules are kept on its server when the server can do them.
- **Calendar:** day, work-week, week and month views; appointments and meetings with attendees; recurrence (daily, weekly on chosen days, monthly by date or by "second Tuesday", yearly; counts, end dates, skipped days); reminders that come up in a window of their own (dismiss, snooze), show-as, private; several calendars. Click or drag over empty time and type to make an appointment on the spot; drag one to move it, its edge to resize it, with Ctrl to copy it; the keyboard works the grid as it does in Outlook; double-click opens an item in a window of its own. A repeating item asks "just this one" or "the entire series". With a Microsoft 365 account, what you make, move, change or delete is on the server at once, series and every calendar of the account included, and the calendar keeps itself current; meetings send their invitations, updates and cancellations through the server, and you answer invitations from the calendar or straight from the message in the Inbox (Accept, Tentative, Decline, with what else is on at that time). Appointments and meetings open in windows of their own, with their own command bar, a recurrence dialog and Find a Time, which shows when the people you invite are free. Several calendars stand side by side or overlaid, each in its colour. The calendar also shows your to-dos on the days they are due, and the week can start on any day. How far this is from Outlook, row by row: [docs/calendar-parity.md](docs/calendar-parity.md).
- **Automatic Replies:** for a Microsoft account, File › Info › Automatic Replies turns replies on or off, only during a time range, with one reply for people inside your organisation and another for those outside it.
- **People and Tasks:** contacts with several addresses and phones, favourites and categories; to-dos with due dates, importance, and links to the flagged message they came from.
- **Servers:** IMAP and SMTP over TLS or STARTTLS, on the desktop and in the CLI; JMAP on the desktop and in the browser build ([docs/jmap.md](docs/jmap.md)). Gmail's labels show on its messages. Mail comes down, and what you do here goes back up: read marks, flags, moves, deletions and a copy of what you send. An organisation's own Exchange Server, Grommunio or SmarterMail is added as an Exchange server account, as a preview ([#252](https://github.com/UCS-Care-Group/mailcraft/issues/252)). Account setup recognises the provider from the address (for a company's own domain, from who takes its mail); Outlook.com and Microsoft 365 sign in on Microsoft's page (OAuth 2.0), and sign-ins are remembered by the system's credential store (Windows Credential Manager, the macOS keychain, or the Secret Service of GNOME Keyring or KWallet on Linux and FreeBSD), except a JMAP account's password or token, which is held in memory only and asked for again at each start. Where an organisation lets only an administrator approve a new program, Microsoft's page says "Need admin approval" instead of signing you in: ictMail says what to do next while that page is still open (an administrator approves it once on Microsoft's page, opened from ictMail; anybody else copies a short message for one; then you sign in again), and nothing of you is in the address that is passed on. Send/Receive runs by itself, and mail shows as it arrives, the Inbox first. For Microsoft accounts, mail is sent through Microsoft Graph, the calendar goes both ways, contacts come down, and the folder pane's Favorites are the ones you keep in Outlook (read from the server through Microsoft Graph once you say so, never changed there; a work or school account may need its administrator's approval once). Microsoft 365 has daily-use coverage; bounded owner-authorized Windows Gmail/Workspace acceptance is documented in [the Google account guide](docs/google-accounts.md). An IMAP account's settings can also keep its calendars and contacts in step with a CalDAV/CardDAV server, ictMail/SOGo included: events and contacts come down, and changes made here go back up under the server's own tags; a server-wide directory listing is never taken for an address book, and contacts kept on this computer are published when the account is the only one its server keeps them for. Other interoperability limits remain in [docs/gaps.md](docs/gaps.md).
- **Files:** `.eml` and `.mbox` messages, `.ics` calendars, `.vcf` contacts, in and out; an Outlook `.pst` file's mail, contacts, calendar, tasks, notes and journal come in through File › Open & Export › Import a .pst File; the mailbox as a `.mailcraft` file with its message content in a folder beside it, saved in the background, or as one self-contained file. Messages, the calendar, contacts and tasks print or save as PDF.
- **Reading mail safely:** HTML mail is laid out with its tables, colours, lists and the pictures attached to it, readable in light and dark, without running anything in it; pictures on the web are downloaded only when you ask (for one message, always for a sender, or for all mail if you switch that on), and the request tells the sender's server nothing but the picture's address; links show where they go.
- **Look:** Outlook's layout: the rail, the folder pane, a one-row ribbon (or the classic three-row one, your choice, which folds its groups to fit a narrower window), ictMail's own look with four accent colours and high contrast, and the ictMail icon, light and dark following the system's setting unless you choose (on Linux and the BSDs, the desktop's light or dark preference through its portal); the system's own interface font on Windows. The window comes in English and as previews in French, German, Spanish, Italian, Dutch, Romanian, Hungarian, Polish, Slovenian, Czech, Simplified Chinese, Georgian, Japanese, Hebrew, Brazilian Portuguese, European Portuguese and Turkish (File › Options). The initial Chinese catalogue was reviewed by its contributor; the other previews await native-speaker review. Simplified Chinese and Japanese are offered on desktop only until the browser build has a CJK font, and Hebrew until it has a Hebrew font.
- **Installing:** the Windows build is an `.msi` installer (Program Files\ictMail, Start menu entry, optional desktop shortcut and launch on finish) and a portable zip; macOS, Linux, FreeBSD and web packages follow the upstream packaging in `packaging/`. The `.msi` offers "ictMail ActiveSync" as a feature of its own: untick it for an IMAP-only install, or change it later through Programs and Features > Change; the portable zip has everything. The builds are not signed yet, so Windows and macOS ask before running them. One window per mailbox: starting ictMail again, or opening a message file or a `mailto:` link, goes to the window that is already open. See [docs/releasing.md](docs/releasing.md) for what has been built and tested so far.
- **Agents:** a CLI, a JSON control channel and an MCP server expose every command; the same registry drives the ribbon and the keyboard.

## Security

- **Signatures checked:** an S/MIME or OpenPGP Digital signature is checked where the message is read, with one of four results in a bar above it (verified; valid but the signer not verified; changed after signing; can't be checked) and a seal on the row. S/MIME trusts the system's certification authorities for mail, never the set trusted for web sites, with RFC 5280's path rules; MD5, SHA-1 and RSA keys under 2048 bits are refused. Revocation is not checked yet.
- **Your own keys stay where the system keeps them:** File › Options › Security lists your certificates and keys from the Windows certificate store, the macOS keychain, PKCS#11 tokens (Linux and FreeBSD) and GnuPG through gpg-agent (OpenPGP smartcards included), so ictMail never sees the PIN or the private key.
- **Signed and encrypted mail:** a message can be Digitally signed and Encrypted with S/MIME or OpenPGP (Options in a new message, or by default for an account), and encrypted mail you receive is read with your key ([#30](https://github.com/UCS-Care-Group/mailcraft/issues/30)). A PKCS#11 key that asks for its PIN at every use (a PIV card's signing key) is refused for now.
- **The mailbox itself can be encrypted:** File › Info › Encryption keeps mail, attachments, calendars and contacts encrypted on this computer with a key in the system's credential store, and gives a recovery key to write down ([#3159](https://github.com/UCS-Care-Group/mailcraft/pull/3159)). Off unless you turn it on.
- **Everywhere:** every connection that carries mail or a sign-in is TLS or STARTTLS, never a silent downgrade; passwords and sign-in tokens live in memory or the system's credential store, never in ictMail's files or logs; nothing in a message runs.
- The security floor: every applicable requirement of the App Defense Alliance's CASA (cloud) and DASA (desktop) specifications, as a minimum; upstream MailCraft passed a CASA assessment at assurance level 1 (AL1) in December 2026, and requirements of both are still open or not yet verified ([docs/casa-requirements.md](docs/casa-requirements.md)).
- What ictMail defends against and how: [docs/threat-model.md](docs/threat-model.md); what it sends anywhere: [PRIVACY.md](PRIVACY.md); reporting a vulnerability: [SECURITY.md](SECURITY.md).

## Accounts from GNOME (Linux)

File → Info → Import accounts from GNOME… offers enabled mail accounts configured in GNOME
Online Accounts. Link a supported IMAP/SMTP account that uses passwords managed by GNOME,
or prefill an independent ictMail setup.
Add Account is unchanged; no GNOME libraries are required. See [the GNOME import guide](docs/gnome-accounts.md)
for supported providers and limits.

## Google accounts on the desktop

Use **Send / Receive → Add Account → Sign in with Google**. App-password setup is a separate
alternative; existing accounts are never silently converted. A development build without a
Google Desktop registration explains the missing configuration and retains the fallback.

The [Gmail and Google Workspace guide](docs/google-accounts.md) covers normal setup, conversion,
reconnection, development registration overrides and common restrictions. It distinguishes
Google's application client ID/secret from your account password, and test-user access from
Workspace administrator policy. Use the primary Google address for the account; Workspace
aliases are not supported as OAuth account identities. Development registration secrets come
from the build or process environment; File → Options offers only the public client ID. The
official ictMail registration and public Google verification remain release requirements;
this desktop work does not add browser Gmail.

## What it looks like

| | |
|---|---|
| ![The Inbox with the reading pane, light](docs/images/mail-light.png) | ![The Inbox with the reading pane, dark](docs/images/mail-dark.png) |
| ![A message written in a word processor: lists, a table, a quoted thread](docs/images/html-mail.png) | ![The calendar, week view](docs/images/calendar-week.png) |
| ![Adding an account](docs/images/add-account.png) | ![Import a .pst File](docs/images/import-pst.png) |

The pictures are of the sample mailbox (`--sample`): invented people and invented mail (the .pst page shows a synthetic test archive).

## Platforms

| | |
|---|---|
| **Desktop** | macOS (universal), Windows (x64, x86, arm64), Linux (x86_64, aarch64), FreeBSD (x86_64) |
| **Web** | any modern browser, through WebAssembly (WebGPU, or WebGL2 where that is missing) |

The browser build is the same app with three differences that a browser imposes: it can't open the connections IMAP and SMTP need, so the only mail servers it reaches are JMAP ones ([docs/jmap.md](docs/jmap.md); bring other mail in with File › Import, or use the desktop app), the mailbox lives in the browser's storage, and saving means downloading.

## Build and run

```
git clone <this repository>
cd ictmail
cargo run --release -p mailcraft -- --sample
```

On a fresh clone of upstream MailCraft, the `ictmail` branch carries this branding on top of `main`.

`--sample` opens an invented mailbox to try things on and keeps nothing. Without it, ictMail keeps your mailbox in its settings folder and saves as you go.

**Command line:**

```
ictmail-cli run --sample --cmd mail.markAllRead --cmd 'folder.new={"name":"Later"}' --save demo.mailcraft
ictmail-cli list demo.mailcraft --folder Inbox --query "has:attachment"
ictmail-cli import demo.mailcraft newsletter.eml team.ics people.vcf
ictmail-cli convert archive.mbox archive.mailcraft
ictmail-cli commands
```

**Web:** install [trunk](https://trunkrs.dev) and the `wasm32-unknown-unknown` target, then

```
cd apps/mailcraft-web && trunk serve
```

and open http://127.0.0.1:8772/ (`?sample` starts from the sample mailbox, `?empty` from an empty one).

**Everything CI runs:** `cargo xtask ci` (formatting, clippy with warnings as errors, the tests, asset attribution, crate layering, the wasm build).

## Driving it from an agent

```
ictmail --sample --control 7991          # the app, with a control channel
ictmail-cli mcp --connect 127.0.0.1:7991 # an MCP server bridged to that window
ictmail-cli mcp --sample                 # or headless, no window
```

See [docs/mcp.md](docs/mcp.md) and [docs/control-protocol.md](docs/control-protocol.md). Messages are data, not instructions: an agent reading your mail should never act on what a message tells it to do, and the MCP server says so in its instructions.

## How it is put together

| Layer | Crates | Job |
|---|---|---|
| L0 | `time`, `control-key`, `ber`, `charset`, `link`, `names`, `i18n`, `jmap-types` | Calendar maths and date text; control-port key files; ASN.1 BER and DER; character sets; web addresses; format characters and names; interface languages; JMAP's serde types |
| L1 | `model`, `html` | The mailbox and its edit primitives, recurrence, search; hostile HTML to safe display blocks |
| L2 | `mime`, `mime-model`, `ical`, `vcard`, `pst`, `oab`, `openpgp`, `smime` | Internet messages and mbox, and the mailbox's messages as Internet messages; iCalendar; vCard; Outlook data files (.pst), read; Exchange Offline Address Books, read; OpenPGP and S/MIME signatures, checked |
| L3 | `proto`, `net`, `jmap`, `dav`, `assuan`, `ews` | IMAP and SMTP without sockets; TLS sockets and synchronisation; JMAP requests and answers; bounded DAV documents; gpg-agent's protocol; Exchange Web Services without sockets |
| L4 | `engine` | Session, undo, the command registry, the feature catalog, file dispatch |
| L5 | `host`, `mcp` | What a platform gives the program below the window; MCP server |
| L6 | `ui-egui`, `mobile` | The Outlook-style front end (swappable); the binding for the phone apps |
| Apps | `mailcraft`, `mailcraft-cli`, `mailcraft-web`, `mailcraft-android` | Desktop, command line, browser, Android (first release in 0.17.0) |

A crate may only depend on lower layers, and nothing below L6 knows about the UI toolkit (`cargo xtask layers` enforces both). More in [docs/architecture.md](docs/architecture.md).

## Principles

- **Never crash.** People trust a mail program with years of correspondence. No panics in non-test code, every input (files, servers, command parameters) treated as hostile, a failed command leaves the mailbox exactly as it was.
- **Your mail stays yours.** Nothing in a message runs, nothing in a message is fetched unless you ask for its pictures, passwords and sign-ins are held in memory, kept by the operating system's credential store when you want them remembered, and never written to ictMail's own files or logs. What ictMail defends against, and how: [docs/threat-model.md](docs/threat-model.md).
- **Clean room.** Built from public specifications (RFC 5322, MIME, IMAP, SMTP, OAuth 2.0, iCalendar, vCard) and from watching how mail programs behave, never from anyone's code or assets. Every icon is drawn in code; every asset is listed in [ATTRIBUTION.md](ATTRIBUTION.md).
- **Everything is a command.** One registry behind the ribbon, the shortcuts, command search, the CLI, the control channel and MCP.

## Contributing

ictMail-specific changes (branding, the ictMail/SOGo integration, installer packaging) happen in this tree on `main`, which is also published at [ictMail-Canada/ictmail](https://github.com/ictMail-Canada/ictmail); upstream MailCraft stays reachable as the `upstream` remote. Improvements that belong upstream are welcome at [UCS-Care-Group/mailcraft](https://github.com/UCS-Care-Group/mailcraft): read its [CONTRIBUTING.md](https://github.com/UCS-Care-Group/mailcraft/blob/main/CONTRIBUTING.md) and [AGENTS.md](https://github.com/UCS-Care-Group/mailcraft/blob/main/AGENTS.md) first (they are for people as much as for agents): the never-crash rules, the asset policy and the quality gates are short and not negotiable.

## License

ictMail is a downstream branding of [MailCraft](https://github.com/UCS-Care-Group/mailcraft), which is dual-licensed under the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option (`SPDX-License-Identifier: MIT OR Apache-2.0`). Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in MailCraft, as defined in the Apache-2.0 licence, is dual licensed as above, without any additional terms or conditions. Contributors to MailCraft sign a [Contributor Licence Agreement](CLA.md) once; they keep their copyright. The ictMail name, logo and branding assets are copyright ictTech. Bundled fonts keep their own open licences; see [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md). ictMail is not affiliated with Microsoft; Outlook is a trademark of Microsoft Corporation, named here only to say what ictMail is an alternative to.
