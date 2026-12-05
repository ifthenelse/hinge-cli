# Authentication

hinge-cli has no official login: Hinge's own sign-in requires a device-bound check this CLI can't produce
(the server expects a hardware-backed attestation tied to the real app, not just a phone number and a code).
So it reuses the session your own Hinge app already has, captured once from your own phone.
Hinge's terms may forbid this; automation can get an account flagged. Use your own account only.

## Capture (once, per device)
Run `hinge auth capture`. It starts the local capture step for you and prints exactly what to do on
your phone, in order. **It already saves the session when it succeeds**: you do not run `auth import`
afterwards. It needs [mitmproxy](https://mitmproxy.org) installed (the command tells you if it isn't).

While it waits (up to 5 minutes) a spinner and a progress bar on stderr show the elapsed and remaining
time; they only appear in a terminal and never with `--json`. The wait ends the moment the session is
captured. Then the command checks the session with the same call as `hinge auth status` and prints a
green `✔` or a red `✘` (plain `OK:` / `ERROR:` / `WARN:` when output is not a terminal; `NO_COLOR` turns
colours off). If that check fails, the saved file is kept and the message says so.

- **VPN:** keep it OFF only while capturing, because the phone and the computer must reach each other on
  the same Wi-Fi. When the success line appears, turn the phone's Wi-Fi proxy off, remove the mitmproxy
  certificate, then switch the VPN back on.
- **What `mitm.it` is:** a page that only exists while the phone's traffic goes through the proxy this
  command starts. It serves the certificate of the local mitmproxy. The phone must trust it so the proxy
  can read the Hinge app's requests; only the authorization headers are kept, nothing else is stored.
  Trusting it also lets the proxy read all the phone's HTTPS traffic until the certificate is removed.
- **Ctrl+C:** stops the capture cleanly. It stops mitmproxy, removes the temporary files and prints
  "Cancelled. Nothing was saved."

**Manual steps (only if you capture by hand instead of `auth capture`, or need a non-interactive
capture; `auth import` is for this case only):**
1. Install [mitmproxy](https://mitmproxy.org) and run `HINGE_OUT=hinge-session.json mitmdump -s tools/hinge_token.py`.
2. On the phone: set the Wi-Fi proxy to this computer (port 8080), open `http://mitm.it`, install the profile and enable full trust under Settings → General → About → Certificate Trust Settings. Turn any VPN off.
3. Force-quit and reopen Hinge. When `hinge-session.json` appears, stop mitmproxy.
4. `hinge auth import hinge-session.json` (saves the session and deletes the file). The file can also be a
   HAR export from a phone proxy app or a saved `curl` command: only the allow-listed headers of the newest
   Hinge request are kept. Delete the original capture afterwards, it holds a live token.
   `auth import` checks the new session first and refuses to save one that is expired or rejected. It also
   refuses while a working session is already saved (run `hinge auth logout` first); an expired saved session
   is replaced, with a notice.
5. Undo the phone changes: proxy Off, remove the mitmproxy profile, VPN back on.

## Storage
- Default: `~/.config/hinge-cli/session.json` (`%APPDATA%\hinge-cli\session.json` on Windows), mode 0600 where the OS supports it.
- Password manager: set `HINGE_SESSION_REF` to an `op://`, `bw://`, `keychain://` or `cmd://` reference holding the same JSON. Nothing is written to disk.
- `hinge auth logout` deletes the saved session (`✔ signed out`, or `⚠ nothing to delete` if there was none). Tokens expire; repeat the capture when `hinge auth status` fails.

## Note: user agent
`hinge auth import` keeps only an allow-list of headers and no longer stores `user-agent`: every request
the CLI sends identifies as a generic Android phone instead (`src/api.rs`). Sessions imported by an
older version still work; their stored `user-agent` is ignored.
