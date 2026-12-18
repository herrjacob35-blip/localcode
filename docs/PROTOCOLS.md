# Platform and service protocol notes

This document records the deliberately small protocol subsets used by
localcode. Platform, JSON/network, local-AI, and read-only Git surfaces exist
through Phase 10. LSP and AI UI streaming remain planned.

## Linux X11 subset

The backend accepts local `DISPLAY` forms such as `:0` and `unix:0`, connecting
only to `/tmp/.X11-unix/XN`. It performs the X11 version 11 setup handshake,
uses a matching MIT-MAGIC-COOKIE-1 record from `XAUTHORITY` or `~/.Xauthority`
when present, creates/maps a top-level window, sets `WM_NAME`, and advertises
`WM_DELETE_WINDOW`. Requests and setup/auth data are bounded. It handles core
Expose, ConfigureNotify, DestroyNotify, ClientMessage, KeyPress/Release,
ButtonPress/Release, MotionNotify, and SelectionRequest/Notify events. Key
events expose X11 keycodes; layout mapping is not implemented.

Plain-text `CLIPBOARD` selection transfers support `UTF8_STRING` and `TARGETS`
up to 16,000 UTF-8 bytes. Larger transfers using the ICCCM `INCR` mechanism
are not implemented. DPI is estimated from the default screen's physical
dimensions and does not track monitor changes.

Presentation reads the root visual, pixmap format, image byte order, and
maximum request length from the setup reply. Only TrueColor visuals with
16/24/32 bits per pixel and contiguous non-overlapping RGB masks are accepted.
Dirty regions are encoded as ZPixmap `PutImage` requests split to the server's
request-size limit; unsupported visual formats return an error.

## Windows subset

The Win32 backend registers a window class, creates/shows a top-level
`WS_OVERLAPPEDWINDOW`, and uses the native message queue for key, Unicode
UTF-16 text-unit, mouse, resize, paint, and close events. It reads per-window
DPI and supports bounded `CF_UNICODETEXT` clipboard transfers. The native API
surface is handwritten FFI; no Windows crate is used.
The GDI presenter sends dirty rectangles from a top-down 32-bit `BI_RGB` DIB.

## Ollama and OpenAI-compatible subset

The Phase 8 HTTP client accepts loopback `http://` URLs and returns bounded
header/body data. Request bodies are UTF-8 JSON. Response bodies may use
`Content-Length`, close-delimited transfer, or chunked transfer encoding.
NDJSON is parsed one bounded line at a time; SSE blank-line events carry
optional `event` names and newline-joined `data` fields.

The mock server listens only on `127.0.0.1:11434` and serves model-list,
Ollama chat, OpenAI model-list, and OpenAI chat-completion-style responses.

## LSP subset

The optional client launches a user-configured server only when enabled. It
uses stdio `Content-Length` framing, JSON-RPC 2.0 initialize/initialized
messages, and bounded request/notification/response messages. The initial
feature set is diagnostics, hover, definition, and completion. Document
synchronization and live editor integration are not implemented in Phase 11.

## Other planned protocols

- **Ollama:** local `/api/tags` model discovery and streaming `/api/chat`.
- **OpenAI-compatible local server:** model listing and streaming chat
  completion endpoints; host policy remains loopback-only by default.
- **LSP subset:** JSON-RPC over stdio with `Content-Length` framing; diagnostics,
  hover, go-to-definition, and completion only.

Protocol request/response sizes, timeouts, JSON limits, and host restrictions
will be specified with their implementation phases.
