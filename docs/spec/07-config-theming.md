# SPEC 07 — Configuration, keymaps, themes, i18n

## 1. Files: one, plus one optional directory

FinalCommander is a **single executable**. Themes, keymap profiles, language catalogues and
help are compiled in, so the program is fully usable with nothing else on disk.

| Path | What | Required? |
| --- | --- | --- |
| `fcmd.toml` | **all** user settings: options, `[[theme]]` blocks, `[[keymap]]` blocks, filters, associations, user menu, remote sites (no secrets), terminal key fixes | no |
| `fcmd-secrets.vault` | keys and passwords: `FCMDVLT1`, salt, PBKDF2-HMAC-SHA256 rounds (600 000), nonce, then JSON sealed with AES-256-GCM (`crates/fcmd/src/vault.rs`). The password is kept in memory and forgotten after five minutes without a key | written when a secret is first kept |
| `fcmd-state.toml` | remembered state beside it: histories, last session, panel paths, viewer positions | written only if there is something to remember |
| `plugins/` | the **only** directory ever read: one file per plugin | no |
| `fcmd-jobs/` | the journals of the copies and moves that are running, beside the configuration (SPEC 03 §5a): made by the first job that needs it and removed with the last journal in it | there only while a job runs, or after a crash |

Discovery, in order:

1. `--config <file>` / `--plugins <dir>` (and `$FCMD_PLUGINS`);
2. **portable**: an `fcmd.toml` next to the executable — a release zip or a USB stick needs no
   setup, and nothing is written outside that folder;
3. otherwise the per-OS config location, as a single file: `~/.config/fcmd.toml`,
   `~/Library/Application Support/fcmd.toml`, `%APPDATA%\fcmd.toml`. Note the absence of a
   directory of our own — there is one file to back up and one file to delete.

`fcmd --paths` prints all three locations and says whether each exists. `fcmd --dump-config` prints
the effective configuration (including the themes it carries) with provenance
(`default` / `fcmd.toml` / `--set`), which is what a bug report should include.
Sections inside `fcmd.toml`: `[general]`, `[panel]`, `[operations]`, `[viewer]`, `[editor]`,
`[ui]`, `[terminal]`, `[[theme]]`, `[[keymap]]`, `[[filter]]`, `[[sync]]`, `[[highlight]]`, `[[assoc]]`,
`[[menu]]`, `[[site]]`, `[keys.local]`.

## 2. fcmd.toml (shape, with defaults)

```toml
[general]
confirm = { delete = true, delete_nonempty = true, overwrite = true, exit = false,
            drag_drop = true, esc_closes_panel = false }
portable = false
# Ask GitHub once a day whether a newer release is out (SPEC 11 §5). Off: the program opens
# no connection the user did not ask for, and turning this on is the asking.
update_check = false
single_instance = false

[panel]
view = "full"
sort = { key = "name", reverse = false, dirs_first = true, selected_first = false,
         natural = true, case_sensitive = "auto", chain = ["name"] }
show_hidden = true
allow_reverse_sort = true
mouse = true
quick_search = "alt"            # alt | plain | off   (FAR vs mc behaviour)
dir_size_on_enter = false
size_one_filesystem = false     # measuring a folder stops at a mount point, as `du -x` (SPEC 02 §3c)
watch = true
columns_brief = 3

[operations]
copy_buffer = "auto"
preserve = ["mtime", "mode", "xattrs"]   # read today; atime, btime, owner, acl, hardlinks are not
verify = false
on_conflict = "ask"
concurrency = { local = 1, remote = 4 }   # what the binary reads today is general.job_queue
delete_to_trash = true
wipe_passes = 1

[viewer]
wrap = "off"                    # off | char | word
tab_width = 8
remember = true                 # open a file where it was left (SPEC 05 §1.12)
pixels = "auto"                 # auto | kitty | iterm | sixel | off (SPEC 05 §1.14a)
cell_width = 0                  # a cell's size in pixels, for sixel; 0 asks the system
cell_height = 0
external = ""                   # the other viewer, for Alt+F3: "less {file}" (SPEC 06 §5a)
use_external = false            # F3 runs it, and Alt+F3 is ours
detect_dump = true
max_line = 10000

[editor]
tab_width = 4
expand_tabs = true
auto_indent = true
trim_trailing = false
keep_eol = true
max_open_size = "256MiB"
undo_depth = 1000                 # steps Ctrl+Z can take back per file (SPEC 05 §2.2g)
external = ""                     # the other editor, for Alt+F4: "vim +{line} {file}" (SPEC 06 §5a)
use_external = false              # F4 runs it, and Alt+F4 is ours
line_numbers = false              # number the lines in a margin; Alt+N per file (SPEC 05 §2.2k)
remember = true                   # reopen a file where the cursor was left (SPEC 05 §1.12)
# [[editor.replace]]              # a replacement kept by name, for Alt+Shift+F7
# name = "trailing commas"
# find = ",\\s*$"
# with = ""

[ui]
theme = "commander"
keymap = "far"
icons = false                   # nerd-font glyphs
menu_bar = "auto"               # auto | always | never
key_bar = true
syntax = true                   # colour the languages and markups we recognise
clock = false
window_title = true             # where we are, in the terminal's window title (SPEC 06 §10b)
language = "auto"
clipboard = true                # ask the terminal to carry the clipboard (OSC 52, SPEC 06 §11)
table = true                    # a .csv, .jsonl or .dbf opens as a table (SPEC 05 §1.11)
file_history = 512              # how many read-or-edited files Alt+F11 keeps

[terminal]
shell = "auto"
pty = true
cwd_sync = true
output_lines = 10000
kitty_keyboard = "auto"
```

CLI overrides: `--set panel.show_hidden=true`, `--theme`, `--keymap`, `--config`, `--portable`.
Environment: `FCMD_CONFIG_DIR`, `FCMD_THEME`, `FCMD_KEYMAP`, `NO_COLOR`, `COLORTERM`.

## 2b. `[[decompile]]` rules

External tools the viewer may call for `F6` (SPEC 05 §1.6). A rule is used only when its
program is on the `PATH`, so the defaults can name tools that are not installed.

```toml
[[decompile]]
name = "javap"            # shown in the status line
match = "*.class"         # `*.ext`, or an exact file name
cmd = "javap -c -p -constants {file}"   # run directly, never through a shell
```

Compiled-in defaults, each active only if present: `javap` (`*.class`), `ilspycmd` (`*.dll`),
`python3 -m dis` (`*.pyc`), `wasm2wat` (`*.wasm`), `objdump -d -C` (`*.o`, `*.so`, `*.a`), `retdec-decompiler` (`*.exe`). A rule in
`fcmd.toml` wins over a default for the same mask. `{file}` is substituted; a rule that forgets
it still gets the path appended.

## 2b-quinquies. `[[archiver]]` blocks

A program on the machine that reads a format this one does not (`docs/05-multiarc.md`). The
language is FAR's MultiArc, so a table out of a `custom.ini` keeps its key names.

```toml
[[archiver]]
name = "unace"                    # in messages and the panel's frame; replaces a shipped table of this name
program = "unace"                 # found on the PATH; the name when left out
extensions = ["ace"]              # without the dot
magic = "2A 2A 41 43 45 2A 2A"    # two-digit hex, separated by spaces (optional)
magic_at = 7                      # where the magic is; the start when left out
magic_only = false                # trust the bytes and ignore the name

List = "v -y %A"                  # required: what lists the archive
Extract = "x -y %A @%L"           # what gets an entry out: F3, F5
Test = "t -y %A"

[archiver.listing]
start = "^Date    Time"           # rows begin after this line; `^` anchors to the line's start
end = "^listed:"                  # and stop at this one
skip = ["Warning"]                # lines dropped wherever they are
rows = ['^(?<size>\d+)\s+(?<name>\S.*)$']   # named captures; `name` is required
dir_attr = "D"                    # this letter in `attr` means a directory
```

The holes in a line are `%A` the archive, `%L` a file holding the names (one per line, UTF-8),
`%P` the password, `%R` the folder inside the archive, `%W` a temporary folder, `%S` extra
switches, `%E<n>` the highest exit code still counted as success, and `%%` a literal `%`. A part
of a line in `{ }` is kept only if a hole inside it came out with something. A line is a
template for an argument list and is **never given to a shell**: it is split on spaces once,
while being filled in, and a value with a space in it stays one argument.

The fields a row may capture are `name`, `size`, `packedSize`, `attr`, `crc`, and `mYear`
`mMonth` `mDay` `mHour` `mMin` `mSec`. The patterns are Rust's `regex`, which has no
backreferences and no lookaround; a pattern that uses either is refused at startup.

**Read only.** Only `List`, `Extract`, `ExtractWithoutPath` and `Test` are accepted. A block
with a line for an operation that would change an archive — `Add`, `Delete`, `Move`, `SFX` and
the rest — is refused, by name: a program driven from a table may read and never write
(`docs/05-multiarc.md` §9).

**Order.** The configuration's blocks are asked first, then the shipped `7z` table. A block
named `7z` *replaces* the shipped one rather than sitting beside it, which is how its switches
are changed. A format this program reads itself (zip, 7z, the tar family, `ar`, the bare
compressors) is never handed to a table, whatever the table claims.

**A wrong block** is a startup warning naming the block and the reason — no `List`, a pattern
that does not compile or has no `name`, a magic that is not hex, a brace never closed, a line
for an operation that writes — and is left out whole, never installed half-working. The other
blocks, and the shipped table, still answer.

## 2b-quater. `[[codepage]]` blocks

Which code pages the viewer's `F8` walks, and what to call them (SPEC 05 §1.12).

```toml
[[codepage]]
id = "KOI8-R"             # the WHATWG name; `koi8-r`, `cp-1251` and a bare `1251` are read too
name = "Russo"            # optional: what the list calls it
favourite = true          # `F8` walks only the favourites
```

With no block marked `favourite`, `F8` walks the five pages the program handles itself.
`Shift+F8` in the viewer edits these, and *Save setup* writes them.

## 2b-ter. `[[mask_group]]` blocks

A named mask list that every mask field can use as `<name>` (SPEC 02 §5b). `<arc>`, `<temp>`
and `<exec>` are there without being written down; a block of the same name replaces one of
them, and any other name adds a group.

```toml
[[mask_group]]
name = "images"           # what goes between the angle brackets; case does not matter
mask = "*.png,*.jpg,*.svg" # a mask list, which may name other groups: they nest
```

`F9 → Options → File masks` edits these, and *Save setup* writes them.

## 2b-bis. `[[highlight]]` groups

Which rows the panel paints differently, and how (SPEC 02 §5). A group is a condition and an
ink; the first group that matches a row decides, and FAR's built-in six come after all of them.

```toml
[[highlight]]
name = "Rust"             # named, so a warning about it can say which group
mask = "*.rs"             # a mask list, with the groups a filter knows: `<arc>`, `a|b`
fg = "#d7875f"            # #rrggbb, a colour name, idx:N, ansi:N — or a theme key
bg = "idx:235"            # left out, the row keeps the panel's background

[[highlight]]
name = "Fresh"
age = "<=1"               # whole days: <=1, >=30, 7-30
date_field = "create"     # write (the default), create, access, change
fg = "file.archive"       # a theme key follows the theme when it is switched

[[highlight]]
name = "Big and hidden"
size = "1G-"              # 1M-2G, -4K, 1G-; a lone 1M is a lower bound
attrs = "h-s"             # h r x s b, each one optionally after a `-` for "must not"
kind = "file"             # file | dir | both (the default)
fg = "red"
```

A group with no condition is refused — it would paint every row — and one that does not parse
is a warning on the startup screen rather than a reason to refuse to start.

## 2b-sexies. `[[filter]]` blocks

The named panel filters `Ctrl+Alt+S` lists (SPEC 02 §5): a `[[highlight]]` group's conditions
in its own keys, without `fg` and `bg`. Each block is read as the one line the filter bar takes,
so `size = "1M-"` is `size:1M-` and `date_field = "create"` with `age = "<=1"` is
`age:create:<=1`.

```toml
[[filter]]
name = "Old logs"
mask = "*.log"
size = "1M-"
age = ">=30"

[[filter]]
name = "Folders only"
kind = "dir"
```

## 2b-septies. `[[sync]]` blocks

The saved synchronisations `Ctrl+Alt+Y` lists (SPEC 03 §10a): a pair of directories, the four
boxes of the synchronisation dialog, its mask, and the file a run reports to. Read and written
by `fcmd-config` as `Config::syncs` (`SyncCfg`), like every other block; the dialog writes one
when the pair is given a name, replacing a block of the same name, and saves the file at once.

```toml
[[sync]]
name = "Evening backup"
left = "~/work"            # the source, when the run is one way
right = "/media/stick/work"
recursive = true           # the default when left out; the other three default to false
both_ways = false
delete_extra = true
by_content = false
filter = "*.rs,*.md"       # optional
report = "~/backup.txt"    # optional: kept as typed, resolved when the run starts
```

The four booleans are always written, on or off, so that a block can be read and believed
without knowing the defaults; `filter` and `report` are left out when empty. `left`, `right`
and `report` take `~`, and a relative path is resolved against the active panel's directory
at the moment of the run.

## 2b2. `[[ai]]`

The language models `ai:` asks (SPEC 06 §14). The first block is the one `ai:` uses;
`ai:<name>: question` picks another. The token is never written here: `token_env` names the
environment variable holding it.

```toml
[[ai]]
name = "claude"
url = "https://api.anthropic.com/v1/messages"
api = "anthropic"            # openai | anthropic | ollama
model = "claude-sonnet-5-5"
token_env = "ANTHROPIC_API_KEY"
system = "Answer briefly, in the language of the question."

[[ai]]
name = "local"
url = "http://localhost:11434/api/chat"
api = "ollama"
model = "llama3"
```

## 2c. `[net]` and `[[site]]`

The netbox's settings and its site list (SPEC 04 §6). No secret ever appears here: a site says
*how* to authenticate and the password or passphrase is asked for when the connection needs it.

```toml
[net]
known_hosts = ""          # empty = ~/.ssh/known_hosts
keepalive_secs = 30       # 0 turns it off
fetch_limit_mb = 512      # the largest remote file `F3` will fetch into a temporary copy

[[site]]
id = "jump"               # shown in the list (Ctrl+Shift+N) and usable by name
host = "jump.example.net"
port = 2222               # 22 when left out
user = "mb"               # the local account name when left out
auth = "agent"            # agent | key:~/.ssh/id_ed25519 | ask
start_dir = "/srv"
group = "work"            # a heading in the site list

# One block per object storage service (SPEC 04 §8). The name is what a path calls it:
# `s3://work@bucket/2024/`. There is deliberately no place here for an access key — a secret
# key is a password, and this file is not where passwords live (SPEC 04 §8.5).
[[s3]]
name = "work"             # empty name = the default, reached by `s3://bucket/`
endpoint = ""             # empty = AWS itself; else `https://minio.lan:9000`
region = "eu-west-1"      # empty = $AWS_REGION, $AWS_DEFAULT_REGION, the profile's own in ~/.aws/config, us-east-1
path_style = false        # left out = by host for AWS, by path for everything else
credentials = "env"       # env | aws | aws:<profile> | anonymous — `net.s3.profile` chooses one from a list
listing_cap = 100000      # rows a listing with no delimiter may gather; 0 = no limit
```

## 2c-quater. `[compare]`

What counts as the same file when the two panels are compared (SPEC 03 §11). The comparison
dialog writes exactly these keys.

```toml
[compare]
case = false              # match the names with their case
size = true               # a different size is a difference
time = true               # a different time is a difference
seconds = 0               # times this many seconds apart are the same moment
contents = false          # read the bytes
when_time_differs = false # read them only where the times differ
fragment_kb = 0           # read only the first so many KiB; 0 = all of it
ignore_eol = false        # line endings alone are not a difference
selected_only = false     # compare only what is selected
stop_on_first = false     # stop at the first difference
newer_only = true         # select only the newer copy, not both sides
subdirs = false           # compare the whole of both trees (SPEC 03 §11b)
depth = 0                 # how deep when it does; 1 = the two directories, 0 = all the way
```

## 2c-ter. `[cmdline]`

```toml
[cmdline]
# The prompt (SPEC 06 §7.0b). FAR's letters, plus `$r` for ` (branch)` in a git repository and
# `%GITBRANCH%` for the bare branch name.
prompt = "$p$r$g "
# A line typed with a space in front runs and is not kept in the command history, as bash's
# `HISTCONTROL=ignorespace` has it (SPEC 06 §7.0c). `false` keeps every line that runs.
history_ignore_space = true
```

## 2c-quinquies. `[find]`

```toml
[find]
# Which index Alt+F7 may ask instead of walking, when its box is ticked (SPEC 06 §1e).
# ""    the system's own, where one is on the PATH: plocate or locate, mdfind, es
# "off" none, ever — the box leaves the dialog
# or a command line that prints one path per line, {root} being the folder to look under
# and {name} the letters the name must hold (which may be none):
#   index = "fd --absolute-path --base-directory {root} {name}"
index = ""
```

## 2c-sexies. `[print]`

```toml
[print]
# What Alt+F5 runs to print the files under the cursor or marked, the file in the viewer, or
# the editor's text (its block, when there is one). {file} takes one quoted file at a time and
# the line is run once for each; a command without it gets the files after it.
# ""  the system's own: lp, else lpr; Notepad's /p on Windows
#   command = "lpr -P office"
#   command = "pr -h {file} {file} | lp"
command = ""
```

## 2c-bis. `[drives]`

Which columns the change-drive dialog shows and which drives it lists (SPEC 10 §4.3). FAR keeps
the same settings in one `DriveMenuMode` word; this is that word written out, and the dialog's
own `Ctrl`-and-a-digit keys write straight into it.

```toml
[drives]
show_type = true          # Ctrl+1  the kind of thing it is
show_device = false       # Ctrl+2  what it is a mount of
show_label = true         # Ctrl+3  the volume's own name
show_fs = true            # Ctrl+4  the filesystem
show_size = true          # Ctrl+5  the total and the free space
show_removable = true     # Ctrl+6  list removable drives at all
show_panels = true        # Ctrl+7  list the panels that are not drives
show_optical = true       # Ctrl+8  list optical drives at all
show_network = true       # Ctrl+9  list network shares at all

# Each panel that is not a drive, on its own: the defaults follow the system (installed
# programs and services start off on macOS), and F9 in the dialog has a box for each.
[drives.panels]
netbox = true
processes = true
sockets = true
programs = true
services = true
tools = true             # the programs fcmd runs, found or not
temp = true
trash = true             # the system's wastebasket: put back, delete for good
```

```toml
# The plugins found that are turned off, by id (Options → Plugins configuration, SPEC 08 §1c).
[plugins]
disabled = ["git-here"]
```

## 2d. The keys the settings dialogs write (implemented today)

§2 above is the shape the configuration is heading for; what the binary reads today is flat and
smaller. The settings dialogs (SPEC 10 §3) edit exactly these keys, and they go in through
`Config::set`, the same function `--set key=value` calls, so the dialog can never write
something the file format does not accept:

| Dialog | Keys |
| --- | --- |
| System | `panel.natural_sort`, `panel.sort_case`, `panel.allow_reverse_sort`, `net.fetch_limit_mb`, `net.keepalive_secs` |
| Panel | `panel.show_hidden`, `panel.dirs_first`, `panel.selected_first`, `panel.reverse`, `panel.view`, `panel.sort`, `panel.quick_search` |
| Interface | `ui.key_bar`, `ui.status_bar`, `ui.syntax`, `ui.keymap`, `ui.window_title` |
| Confirmations | `general.confirm_delete`, `general.confirm_overwrite`, `general.confirm_exit` |

`Save setup` (`Shift+F9`) writes the whole configuration back out, themes declared in the file
included, and what it writes parses back into the same configuration.

## 2e. Every setting, as a list (`Options → All settings`)

The dialogs above group the dozen settings somebody changes often and say what each one
*means*, which a list of keys cannot. This is for the other seventy: the list of every setting
the configuration holds, the value it is at, and the keys to change one. FAR reaches the same
thing by typing `far:config`, and the reason it has one is the count — 311 settings there, and
rather more here than any sensible number of dialogs.

It is **generated from the configuration itself**: the file is dumped, the dump is walked, and
each scalar becomes a row. A setting added to `fcmd-config` is therefore in the list the same
day, and a list that drifts from the struct beside it is impossible. The `[[blocks]]` — the
highlighting groups, the sort groups, the mask groups, the sites, the column sets — are left
out: each is a list with an editor of its own, and a row reading `highlight = [table]` is a row
nobody could do anything with.

The keys: typing narrows the list (seventy keys is too many to walk, and one usually half
remembers the name), `Enter` or `F4` types a value, `Space` flips a `true`/`false` one, `Del`
puts back the value the program was built with — which is the one thing a list of keys cannot
otherwise tell you — and a row that is no longer the built-in value is marked with a `·`.

Every value goes in through `Config::set`, the same function `--set key=value` and the dialogs
use, so a word a setting cannot take is refused with the same sentence rather than written and
found out later. A test holds the two ends together: every row the list can show must be a key
`set` accepts, so the browser can never offer a setting nobody can change.

## 3. Keymaps

```toml
# a [[keymap]] block inside fcmd.toml, put in force by name
[ui]
keymap = "mine"

[[keymap]]
name = "mine"
inherit = "far"
# scope: global | panel | viewer | editor | dialog | terminal
[[keymap.bind]]
keys = ["F5"]                    scope = "panel"   cmd = "file.copy"
[[keymap.bind]]
keys = ["Ctrl+Shift+P"]          scope = "global"  cmd = "app.palette"
[[keymap.bind]]
keys = ["F12", "5"]              scope = "panel"   cmd = "file.copy"        # chord fallback
[[keymap.bind]]
keys = ["Alt+1".."Alt+9"]        scope = "panel"   cmd = "nav.bookmark.go($1)"
[[keymap.bind]]
keys = ["Ctrl+G"]                scope = "panel"   cmd = "shell.apply_to_selection"
[[keymap.unbind]]
keys = ["Ctrl+Q"]                scope = "global"
```

Inside `fcmd.toml` the bindings are `[[keymap.bind]]` and `[[keymap.unbind]]`, tables of the
keymap above them; a bare `[[bind]]` there would be a table of the file's own. The profiles
shipped in `crates/fcmd-cmd/keymaps/` are files of their own, so theirs are plain `[[bind]]`.
There is no separate `keymap.toml`: the help and the manual page once named one, and nothing
ever read it.

Rules: a command may have several bindings; a binding may carry arguments; conflicts are
reported at load time with the file:line of both bindings; `fcmd --check-keymap` validates and
prints the resolved table (also used to generate the help pages).

Modal profile (`vi`) adds `mode = "normal" | "insert" | "visual"` to a binding's scope, with
pending-key timeouts. The keymap engine therefore supports: single keys, modifiers, chords,
ranges, and modal states — nothing else (no scripting in the keymap).

## 4. Themes

```toml
id = "commander"
name = "Commander"
author = "FinalCommander"
variant = "dark"
inherit = ""          # optional: start from another theme and override keys below

[palette]                        # named colours, reused below
blue = "#000080"
cyan = "#00aaaa"
white = "#c0c0c0"
bright = "#ffffff"

[ui]
panel.bg = "blue"
panel.fg = "cyan"
panel.header.fg = "bright"
cursor.bg = "cyan"
cursor.fg = "blue"
selected.fg = "#ffff55"
keybar.fg = "black"
keybar.bg = "cyan"
dialog.bg = "white"
dialog.fg = "black"
error.fg = "#ff5555"

[file]                           # semantic file colours, used by highlight groups
dir = "bright"
exec = "#55ff55"
symlink = "cyan"
archive = "#ff55ff"
hidden = "#808080"
```

- Colours accept hex, `palette` names, 256-index, and `ansi:N` for 16-colour terminals; the
  backend degrades automatically and themes may declare a `[fallback16]` section.
- **Every built-in theme defines every key** — there is a test for it — so adding a key means
  adding it to all of them, and a theme can never be half-coloured. The groups are: `panel.*`
  (background, text, frame, the path in the header, the active panel's inverted title, column
  titles, footer, scrollbar), `cursor.*` and `selected.fg`, `file.*` (the semantic file
  colours), `viewer.*` and `editor.*` (body, status line, selection — `Viewer.Text`,
  `Viewer.Status`, `Viewer.Text.Selected` and the editor's three, which FAR keeps apart from
  the panel's and which the hex pane shares with the editor), `keybar.*`, `status.*`,
  `cmdline.*`, `hmenu.*` (the menu bar), `menu.*` (a
  pulled-down menu or a list: text, frame, title, selection, shortcut, dim), `dialog.*`
  (text, frame, title, input fields, buttons, the chosen button), `warn.*` (a dialog that
  reports a failure), and `error.fg` / `filter.fg` / `search.fg`.
- **The full-screen views are not the panel.** `F3` and `F4` have their own body, status line
  and selection, because FAR's palette does: `Viewer.Text` is `F_LIGHTCYAN|B_BLUE` while
  `Viewer.Status` and `Viewer.Text.Selected` are both `F_BLACK|B_CYAN` — the key bar's colour,
  not the panel header's. Drawing the title with `panel.header.fg` over `status.bg`, which is
  what this did until 0.1.2, mixed two roles belonging to other things and came out wrong in
  every theme where those two happen not to match.
- Menus are not dialogs and do not borrow their colours: in FAR a dropdown is cyan with yellow
  shortcuts while a dialog is grey with cyan fields, and a theme has to be able to say both.
- A floating window **drops a shadow** on what is behind it — two columns to the right, one row
  below, which is FAR's geometry. The shadow darkens whatever is already there (RGB halved, or
  one step down the ANSI palette) instead of painting a colour of its own, so it works in every
  theme and in 16 colours.
- **Built-in themes (compiled in, always available, no files needed):**

  | id | look |
  | --- | --- |
  | `commander` | the classic orthodox blue: dark blue panels, cyan text, yellow selection, cyan key bar — the default |
  | `far` | FAR Manager's own default palette, element for element, from `far/palette.cpp` of `FarGroup/FarManager` (BSD-3-Clause): the sixteen console colours, a cyan bar on the active panel's path, yellow column titles, cyan menus with yellow shortcuts, light grey dialogs with cyan input fields, red warning dialogs. For a user who wants the screen they already know |
  | `black` | black behind everything and nothing else: no bars, no grey grounds; every part told apart by the colour and weight of light text (7:1 against black for what is read), the cursor the brightest text on screen, bold and underlined |
  | `white` | light theme: white background, dark text, blue accents; readable in daylight and on projectors |
  | `matrix` | green phosphor on black, bright green cursor, dim green chrome |
  | `tron` | neon on black: cyan and orange accents, thin bright highlights |
  | `blade` | amber/teal on near-black, warm selection — "blade" |
  | `github-dark` | GitHub's dark terminal palette as terminalcolors.com publishes it: `#010409` ground, `#e6edf3` text, its sixteen colours and `#264f78` selection; dialogs and menus in the same interface's greys |
  | `delphi-dark-2027` | the Delphi IDE's dark theme, read off its editor: charcoal page, cream bold keywords, olive italic comments, azure `{$…}` directives, blue strings, pink numbers, cornflower selection; the IDE's chrome for panels and menus |
  | `delphi-inspiration` | inherits `far` — FAR's classic blue everywhere — and gives only the viewer, the editor, the syntax and the diff Delphi Dark 2027's colours: the panels of one program, the editor of the other |

- **External themes** are `[[theme]]` blocks in `fcmd.toml` (or themes a plugin declares). They
  are read at startup and hot-reloaded when the file changes; a block with the id of a built-in
  overrides it, so a user can retune `commander` without renaming it. `ui.theme = "<id>"`
  selects, `app.theme.next` cycles through everything available, and `fcmd --list-themes` prints
  the resolved list with where each came from (`built-in`, the config file, or `plugin:<id>`).
- Besides colours a theme may say how a key's text is drawn: a `[styles]` table maps a colour
  key to `"bold"`, `"italic"`, `"underline"` or several of them (`"bold underline"`). It is what
  lets a theme with one background everywhere show the cursor, and an IDE's theme draw its
  keywords bold and its comments slanted; a terminal without italics shows the colour alone.
- A theme file may `inherit = "<id>"` and override single keys; unknown keys are a warning, not
  a failure, so a theme written for a later version still loads.
- `fcmd --export-theme <id>` prints a built-in theme as a ready-to-paste `[[theme]]` block
  (`fcmd --export-theme tron >> ~/.config/fcmd.toml`).
- Themes are re-derived from published palettes, never copied from another application's theme
  files (`01-licensing.md` §4).
- `app.theme.next` cycles; a theme change is hot-reloaded, as is any config file change
  (watched), with parse errors shown as a non-blocking banner and the previous value kept.

## 5. Internationalisation

- Fluent catalogues per language in `i18n/<lang>/*.ftl`, compiled in, plus an override
  directory so a translator can iterate without rebuilding (MTN2's approach). They are read by
  our own reader (`fcmd-i18n/src/ftl.rs`, since 0.40) for the part of Fluent they are written
  in: messages over one or more lines, `{ $var }`, string literals, and select expressions on
  a word, a number or its CLDR plural category in each shipped language (Russian one, few,
  many; Chinese none). Terms, attributes and functions are not read. When it replaced the
  `fluent-bundle` crate it gave the same text for every message of every catalogue, with
  numbers in every plural category and with text arguments.
- Shipped languages: **English** (source), **Italian**, **German**, **French**, **Spanish**,
  **Russian**, **Chinese (Simplified, `zh-Hans`)**, and since 0.42 **Ukrainian**,
  **Belarusian**, **Polish**, **Czech**, **Slovak**, **Hungarian**, **Lithuanian** and
  **Portuguese (Brazilian)** — fifteen, the thirteen FAR ships and two more. The words are FAR's
  where FAR has them (`far/farlang.templ.m4`). The help pages exist in English and Italian; the
  others show the English page with a line saying so. Language is chosen in the settings or with
  `ui.language`/`--lang`; `auto` follows the OS locale and falls back to English. Adding a
  language means dropping an `i18n/<lang>/` directory next to the binary — no rebuild.
- Rules: no string concatenation in code; plurals and gender through the select expression; every message has
  an id; `fcmd --i18n-lint` finds missing/unused ids in CI.
- Russian and Chinese drive two requirements that are not optional: full Unicode input/display
  (no codepage assumptions anywhere) and correct double-width layout for CJK. Both are tested
  per language in the snapshot suite, and German/French/Spanish strings are the ones that break
  narrow dialogs, so every dialog has a long-string snapshot test.
- Width-aware layout: labels are measured in terminal columns, dialogs auto-size, and
  truncation happens on grapheme boundaries. CJK/wide and combining characters are tested with
  a dedicated snapshot suite.
- Date/time/size formats follow the locale with an explicit override
  (`ui.date_format = "%Y-%m-%d %H:%M"`, `ui.size_units = "binary" | "decimal"`).

## 6. Migration & compatibility helpers

- `fcmd import --from far|tc|mc|dc <path>` reads what is safely readable from another
  commander's *user* configuration (its keymap assignments, user menu entries, associations,
  bookmark/hotlist paths, FTP site names) and produces our TOML, reporting everything it could
  not map. This touches the user's own data, not the vendor's: no proprietary file format is
  reverse engineered beyond what is needed to read the user's settings, and anything ambiguous
  is skipped with a note.
- Config version field + automatic migration on upgrade, with a backup of the previous file.
