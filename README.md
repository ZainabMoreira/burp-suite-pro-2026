<h1 align="center">Burp Suite Pro 2026 - Web Application Security Testing Platform for Windows 10/11</h1>

<p align="center"><i>Burp Suite Pro 2026 is the professional interception proxy, repeater, intruder, and scanner toolchain used by penetration testers and application security engineers. This page documents requirements, configuration paths, proxy modes, shortcuts, CLI flags, and known Windows fixes for the 2026 desktop build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7c3aed?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Burp Suite Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zainabmoreira.github.io/burp-suite-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Burp Suite Pro 2026 runs a local proxy listening on loopback, captures every HTTP/1.1 and HTTP/2 request your browser sends, and lets you pause, edit, replay, or forward that traffic while the Scanner performs both active and passive analysis on the same target scope.

### What It Does

The Proxy tab intercepts browser traffic so you can inspect headers, cookies, and bodies in flight. Repeater sends hand-edited requests on demand, Intruder fuzzes parameter positions with payload lists, and the Scanner correlates findings across authenticated sessions using recorded logins and crawl scope.

### Who It Is For

Penetration testers running engagements against web apps and APIs, red teamers needing a credentialed proxy in Windows enterprise environments, and developers auditing their own services. A valid Burp Suite Pro license is required for the Scanner, Intruder unlimited speed, and project save/restore.

### What Ships in the Build

The 2026 MSI bundles the Burp launcher, embedded JRE, BApp Store client, browser (Chromium-based), and the headless scanner JAR. Extensions are installed through the BApp Store or dropped into the local extensions folder, and project files use the new `.burp` container with optional encrypted secrets.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 2 cores, x86-64 | 4+ cores, Ryzen 5 / Core i5 class or higher |
| RAM | 4 GB | 8 GB (16 GB for large scans) |
| Display | 1280x720, 100% DPI | 1920x1080, hardware-accelerated GPU |
| Storage | 2 GB free | 10 GB free SSD for project files and logs |
| Network | Loopback only | Loopback plus target egress, RDP-safe |
| JRE | Bundled 21 LTS | Bundled 21 LTS (do not override) |

## Key Features

* **Intercepting Proxy** , pauses and edits HTTP/1.1 and HTTP/2 traffic in both directions before it reaches the browser or server.
* **Repeater and Intruder** , resend modified requests and fuzz parameter positions with sniper, battering ram, pitchfork, and cluster bomb payloads.
* **Scanner 2.0** , runs crawler and auditor phases with recorded login macros and per-issue confidence scoring.
* **Embedded Chromium Browser** , launches a pre-wired browser profile that already trusts the Burp CA so HTTPS interception works without manual cert installs.
* **BApp Store Client** , installs, updates, and rolls back extensions in place with signature checking.
* **Project Files** , saves full history, scope, and configuration to a single `.burp` project container with optional password.
* **Collaborator Client** , generates out-of-band interaction payloads and polls the Collaborator server for DNS and HTTP callbacks.
* **Headless Scanner JAR** , runs crawls and audits without the GUI for CI pipelines using a saved configuration.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\BurpSuite\user.json` | Per-user preferences, UI layout, and last-used project pointer |
| `%APPDATA%\BurpSuite\extensions\` | BApp Store cache and manually dropped JAR/BApp extensions |
| `%LOCALAPPDATA%\BurpSuite\logs\` | App-level logs, scanner error traces, and JRE crash output |
| `%LOCALAPPDATA%\BurpSuite\browser\` | Embedded Chromium profile, cache, and imported certificates |
| `%PROGRAMDATA%\BurpSuite\ca\` | Local CA keystore material and proxy listener certificates |
| `%USERPROFILE%\Documents\Burp Projects\` | Default location for `.burp` project files and saved scan configs |

| Setting | Default | Notes |
|---------|---------|-------|
| Proxy listener port | `127.0.0.1:8080` | Change under Proxy > Options; add a listener per interface for remote devices |
| Scanner concurrency | 10 threads | Raise to 20 on 4+ core systems; watch RAM on large crawls |
| Intercept mode | `Intercept off` | Toggle to on-demand to avoid blocking normal browsing |
| Update channel | `Stable` | `Early Adopter` ships monthly; `Stable` ships quarterly |
| Telemetry | Enabled | Sends anonymous usage counters; disable for air-gapped engagements |
| Log level | `INFO` | Set `DEBUG` only when opening a support ticket |
| Project auto-save | 30 min | Lower to 5 min for long-lived projects on unstable hosts |
| Startup behavior | `Show project selector` | Switch to `Open last project` for single-engagement laptops |

## Backend Comparison

Burp Suite Pro 2026 can drive its capture and scanning engine through different listener backends depending on the engagement shape.

| Backend | Default Port | Throughput (req/s) | Memory (idle scan) | Best For |
|---------|-------------|--------------------|--------------------|----------|
| Loopback HTTP/1.1 listener | 8080 | ~1800 | 420 MB | Browser-driven manual testing |
| Loopback HTTP/2 listener | 8080 (ALPN) | ~2600 | 480 MB | Modern TLS apps and gRPC-web targets |
| Upstream proxy chain | Inherited | ~900 | 520 MB | Corporate egress through a mandated proxy |
| SOCKS5 upstream | 1080 | ~1200 | 500 MB | Pivoting through an internal jump host |
| Headless scanner JAR | N/A | ~3200 | 640 MB | CI pipelines and unattended crawl/audit |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Send request from Proxy to Repeater | `Ctrl+R` |
| Send to Intruder | `Ctrl+I` |
| Send to Scanner | `Ctrl+Shift+S` |
| Forward intercepted request | `Ctrl+F` |
| Drop intercepted request | `Ctrl+D` |
| Toggle intercept on/off | `Ctrl+T` |
| Add current host to scope | `Ctrl+Shift+A` |
| Open site map | `Ctrl+M` |
| Open Repeater tab history | `Ctrl+H` |
| Focus quick search | `Ctrl+/` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--project-file` | `<path.burp>` | Open or create a specific project container |
| `--config-file` | `<path.json>` | Load a saved configuration instead of user defaults |
| `--unpause-spider-and-scanner` | none | Start crawler and auditor automatically after load |
| `--use-defaults` | none | Ignore user config and start from factory settings |
| `--headless` | none | Run scanner without the GUI (Pro only) |
| `--target-url` | `<url>` | Seed the crawl scope with the given target |
| `--scope` | `<regex>` | Restrict scanner scope to matching hosts |
| `--report-output` | `<path.xml>` | Emit the scan report when the run completes |

```bash
BurpSuitePro.exe --headless --config-file "C:\scans\ci.json" --target-url https://staging.example.com --report-output "C:\scans\staging.xml"
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Scan completed, report written |
| `1` | Configuration or license error |
| `2` | Target unreachable or scope mismatch |
| `3` | Scanner aborted by user or watchdog |
| `4` | JRE or extension load failure |

## Troubleshooting

### Browser shows `NET::ERR_CERT_AUTHORITY_INVALID`

The embedded browser is not trusting the Burp CA after a profile reset or a certificate change.

1. Open `Proxy > Options > Import/Export CA Certificate` and export the DER.
2. In the embedded browser launch dialog, choose `Use Burp's CA` and apply.
3. Delete `%LOCALAPPDATA%\BurpSuite\browser\` while Burp is closed to force a clean profile.
4. Relaunch the embedded browser and confirm the padlock on `http://burp`.

### Proxy works for HTTP but HTTPS targets time out

The listener is up but the CONNECT tunnel never completes, usually because a corporate TLS inspection proxy is in the path.

1. Add your egress proxy under `User options > Connections > Upstream proxy`.
2. Import the corporate root CA into `Settings > TLS > Trusted certificates`.
3. Retest with `http://burp` to confirm the tunnel negotiates.
4. If still failing, capture the `logs\` folder output and inspect the CONNECT line.

### Scanner stalls at "crawling" with 0 requests

Crawl scope is empty or the seed URL returns a login redirect that the recorder cannot follow.

1. Confirm the target host is in `Target > Scope`.
2. Record the login macro under `Project options > Sessions` and re-run.
3. Lower concurrency to 5 threads on flaky staging environments.
4. Re-test with the embedded browser first to confirm reachability.

### Burp fails to start with `JVM creation failed`

The bundled JRE is being shadowed by an environment variable or antivirus quarantine.

1. Clear `JAVA_HOME` and `_JAVA_OPTIONS` from the user environment.
2. Repair the install via `Programs and Features > Burp Suite Pro 2026 > Repair`.
3. Exclude `%PROGRAMFILES%\BurpSuite` and `%LOCALAPPDATA%\BurpSuite` from real-time AV.
4. Retest; if the crash persists, run `BurpSuitePro.exe --use-defaults` to isolate config corruption.

## FAQ

### Can Burp Suite Pro 2026 capture traffic from an Android emulator?

Yes. Add a listener on `0.0.0.0:8080`, push the Burp CA to the emulator's system trust store, and set the emulator proxy to the host's LAN IP. Use the `.der` export from `Proxy > Options` for Android 7+ system trust.

### Does the Scanner honor authenticated sessions across crawl phases?

The Scanner reuses recorded login macros per phase when `Project options > Sessions` has a macro bound to the target scope. Re-run the macro when the session expires mid-crawl to keep the auditor authenticated.

### How do I migrate projects from an older 2024 or 2025 build?

Open the legacy project file in 2026, allow the automatic format upgrade when prompted, then save as a new `.burp` container. Keep a copy of the original file until the migrated scan confirms findings match expected counts.

## Notes

Burp Suite, Burp Suite Pro, PortSwigger, and the BApp Store are trademarks of PortSwigger Ltd. This page documents the 2026 Windows desktop build for administrative reference; feature availability follows the licensed edition bundled by your vendor.