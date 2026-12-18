# Platform and service protocol notes

This document records the deliberately small protocol subsets used by
localcode. Only the platform section below is implemented in Phase 1. Ollama,
OpenAI-compatible APIs, and LSP are planned; no model/network client exists yet.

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

## Windows subset

The Win32 backend registers a window class, creates/shows a top-level
`WS_OVERLAPPEDWINDOW`, and uses the native message queue for key, Unicode
UTF-16 text-unit, mouse, resize, paint, and close events. It reads per-window
DPI and supports bounded `CF_UNICODETEXT` clipboard transfers. The native API
surface is handwritten FFI; no Windows crate is used.

## Other planned protocols

- **Ollama:** local `/api/tags` model discovery and streaming `/api/chat`.
- **OpenAI-compatible local server:** model listing and streaming chat
  completion endpoints; host policy remains loopback-only by default.
- **LSP subset:** JSON-RPC over stdio with `Content-Length` framing; diagnostics,
  hover, go-to-definition, and completion only.

Protocol request/response sizes, timeouts, JSON limits, and host restrictions
will be specified with their implementation phases.
