# FlashPad local API

FlashPad can accept text from other programs on your computer and save it as
a new note. For example: a pull request description from your editor, a chat
conversation you want to keep, or the output of a script.

The API is an HTTP server that FlashPad runs on `127.0.0.1` (your own machine
only) while it's open. It is **off by default**.

- [Turning it on](#turning-it-on)
- [Sending a note](#sending-a-note)
- [Reference](#reference)
- [Security](#security)
- [Limits](#limits)

## Turning it on

1. Open **Settings → General → Local API**.
2. Switch on **Accept notes from other apps**. The row then shows the address
   it listens on, `http://127.0.0.1:47600` by default.
3. Use **Copy** to copy the token. Every request has to send it.

You can change the port there too (1024–65535). **New token** replaces the
token, and anything still using the old one stops working.

FlashPad also keeps these settings in `api.json` in its data folder, and
`scripts/flashpad-send` reads them from there:

| OS      | Path                                                      |
| ------- | --------------------------------------------------------- |
| Linux   | `~/.local/share/therbbt.flashpad/api.json`                |
| macOS   | `~/Library/Application Support/therbbt.flashpad/api.json` |
| Windows | `%APPDATA%\therbbt.flashpad\api.json`                     |

## Sending a note

### With `flashpad-send`

`scripts/flashpad-send` is a small Python 3 script (no dependencies) that
reads the port and token from `api.json`, so there's nothing to set up. Put it
on your `PATH`, for example:

```sh
ln -s "$PWD/scripts/flashpad-send" ~/.local/bin/flashpad-send
```

Then send a file, or pipe text in:

```sh
flashpad-send meeting.md
echo "Call the dentist" | flashpad-send --plain
flashpad-send draft.md --title "Release notes" --folder "Drafts" --show
```

| Option           | What it does                                                   |
| ---------------- | -------------------------------------------------------------- |
| `-t`, `--title`  | Note title. Defaults to the text's first line.                 |
| `-f`, `--folder` | Put the note under this top-level note, creating it if needed. |
| `--plain`        | Save as plain text instead of markdown.                        |
| `-s`, `--show`   | Bring FlashPad up with the new note open.                      |

`FLASHPAD_TOKEN` and `FLASHPAD_PORT` override what's in `api.json`.

### A pull request from Kiwi

Kiwi opens a pull request draft in an editor tab. To keep a copy in FlashPad,
send the draft text through `flashpad-send` from Kiwi's terminal. For a pull
request that's already on GitHub, the `gh` CLI can fetch it:

```sh
gh pr view 81 --json title,body \
  --template '# {{.title}}{{"\n\n"}}{{.body}}' \
  | flashpad-send --folder "Pull requests"
```

For a draft you've saved to a file:

```sh
flashpad-send pr-description.md --folder "Pull requests" --show
```

### A chat

Export or copy the conversation as markdown, then send it:

```sh
flashpad-send chat.md --title "Chat: API design" --folder "Chats"
```

Or straight from the clipboard (Wayland: `wl-paste`, X11:
`xclip -o -selection clipboard`, macOS: `pbpaste`):

```sh
wl-paste | flashpad-send --folder "Chats"
```

### With curl

```sh
TOKEN=...   # from Settings -> General -> Local API -> Copy

curl -s http://127.0.0.1:47600/v1/notes \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"content": "# Hello\n\nSent from curl.", "folder": "Inbox"}'
```

### With Postman

Create a `POST` request to `http://127.0.0.1:47600/v1/notes`. On the
**Authorization** tab, choose **Bearer Token** and paste the token. Then send a
raw JSON body like the one in the curl example.

## Reference

Every request needs this header:

```
Authorization: Bearer <token>
```

Request and response bodies are JSON (UTF-8). Errors come back as
`{"error": "<message>"}` with one of the status codes below.

### `GET /v1/status`

Shows whether FlashPad is reachable, and which database notes will go into.

```json
{
  "app": "FlashPad",
  "version": "0.9.9",
  "database": { "id": 1, "name": "Default" },
  "cloudNotebookOpen": false
}
```

### `POST /v1/notes`

Creates a note in the active local database.

| Field      | Type    | Required | Default         | Meaning                                                                                                                     |
| ---------- | ------- | -------- | --------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `content`  | string  | yes      |                 | The note's text.                                                                                                            |
| `title`    | string  | no       | first line      | Defaults to the first non-empty line of `content`, without a leading `#`, and cut to 80 characters. If there is no text, the title is "Untitled". |
| `markdown` | boolean | no       | `true`          | Save as a markdown note. `false` saves it as plain text.                                                                    |
| `folder`   | string  | no       | top level       | Title of a top-level note to file this under. Matching ignores case, and a new top-level note is created if none matches.  |
| `parentId` | number  | no       | top level       | Id of an existing note to file this under. Use this or `folder`, not both.                                                  |
| `show`     | boolean | no       | `false`         | Show the FlashPad window with the new note open. Otherwise the note is added quietly.                                       |

Any other field is an error, so a typo in a field name doesn't get silently
ignored.

Response `201 Created`:

```json
{
  "note": {
    "id": 42,
    "title": "Fix the parser",
    "parentId": 7,
    "isMarkdown": true,
    "createdAt": "2026-12-07T21:04:13"
  },
  "database": { "id": 1, "name": "Default" }
}
```

### Status codes

| Code  | When                                                                                              |
| ----- | ------------------------------------------------------------------------------------------------- |
| `200` | `GET /v1/status` succeeded.                                                                       |
| `201` | The note was created.                                                                             |
| `400` | The body isn't valid JSON, `content` is missing, a field is unknown, or both `folder` and `parentId` were sent. |
| `401` | The token is missing or wrong.                                                                    |
| `403` | The request came from a web page (it had an `Origin` header).                                     |
| `404` | Unknown path, or `parentId` doesn't exist.                                                        |
| `405` | Wrong method for the path.                                                                        |
| `409` | A cloud notebook is open in FlashPad (see [Limits](#limits)).                                     |
| `413` | The body is over 5 MB.                                                                            |
| `503` | FlashPad's database is unavailable, or the app is still starting.                                 |

If nothing answers at all, FlashPad isn't running or the API is switched off.

## Security

- The server listens on `127.0.0.1` only, so other machines can't reach it.
- Every request needs the token. The token is 32 random bytes, kept in
  `api.json`, and on Linux and macOS that file can only be read by your user.
  Treat the token like a password. If it leaks, click **New token**.
- Requests that come from web pages are refused. A browser adds an `Origin`
  header to these, and curl, scripts and editor tools don't send one. So a web
  page can't use the API even if it guesses the port.
- The API can only **add** notes. It can't read, change or delete existing
  ones.

## Limits

- **Local databases only.** Cloud notebooks are handled inside the FlashPad
  window, not by the part of the app that runs the API. While a cloud notebook
  is open, `POST /v1/notes` returns `409` rather than writing to a local
  database you aren't looking at.
- **Create only.** There's no way to append to an existing note yet. A note
  that's open in the editor doesn't reload text that changes underneath it,
  so appending could be overwritten the next time the editor autosaves.
- **No week folders.** The *Week folders* setting applies to notes you create
  in the app. API notes go to the top level, or wherever `folder` or
  `parentId` puts them.
