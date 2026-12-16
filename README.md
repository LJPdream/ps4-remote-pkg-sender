# PS4 Remote PKG Sender v2  
[![ko-fi](https://img.shields.io/badge/Buy%20me%20a%20Shisha%20on-Ko--fi-red)](https://ko-fi.com/M4M082WK8)
[![os](https://img.shields.io/badge/platform-windows%20%7C%20macos%20%7C%20linux-lightgrey)](https://github.com/Gkiokan/ps4-remote-pkg-sender)
[![commits_since_release](https://img.shields.io/github/commits-since/gkiokan/ps4-remote-pkg-sender/v2.10.4)](https://github.com/Gkiokan/ps4-remote-pkg-sender/releases)
[![version](https://img.shields.io/github/package-json/v/gkiokan/ps4-remote-pkg-sender)](https://github.com/Gkiokan/ps4-remote-pkg-sender/releases)  
[![downloads](https://img.shields.io/github/downloads/gkiokan/ps4-remote-pkg-sender/total)](https://github.com/Gkiokan/ps4-remote-pkg-sender/releases)
[![last_commit](https://img.shields.io/github/last-commit/gkiokan/ps4-remote-pkg-sender)](https://github.com/Gkiokan/ps4-remote-pkg-sender)
[![build desktop apps](https://github.com/LJPdream/ps4-remote-pkg-sender/actions/workflows/build-desktop.yml/badge.svg)](https://github.com/LJPdream/ps4-remote-pkg-sender/actions/workflows/build-desktop.yml)

This application has been highly inspired by @irefuse and is a full refactored version of the orginal repo.  

**v3.0.0 (Rust rewrite)**: the desktop app is now built with **Tauri 2 + Rust** on the backend and
**Vue 3 + Vite + Pinia + Element Plus** on the frontend. Rust owns directory scanning, PKG/SFO parsing,
the built-in HTTP file server (Range resume, icon0, heartbeat), the PS4 RPI / PS5 etaHEN / PS4 GoldHEN
clients, the processing-center queue engine and config persistence. The HTTP URL contract, config file
and legacy Electron sources are not kept compatible with v2; the v2.x history stays in git and in the
changelog below. The GUI layout, themes, translations and feature set are preserved.

The app still works on macOS (Apple Silicon), Windows x64 and Linux x64 and provides the same GUI.

> **macOS**: current builds require macOS 13 (Ventura) or newer and are **Apple Silicon (arm64) only**.
> Intel Macs and older macOS versions need an earlier release.

### Desktop builds (macOS / Windows / Linux)

Automated builds run on GitHub Actions: pushes to `master` and `v*` tags build **macOS** (arm64, `.dmg` / `.zip`), **Windows** (x64, portable `.exe` / `.zip`) and **Linux** (x64, `.AppImage` / `.deb`); `v*` tags also publish a GitHub Release with all platforms' assets. See the [desktop build & download guide](BUILD_DESKTOP.md) (中文) for artifacts, release steps and how to open the unsigned builds.

### Performance & tests

    cargo test --workspace          # Rust unit + integration tests (PKG/SFO, scan, HTTP server, devices, queue, net, shell state)
    npm --prefix web test           # Vitest utility tests
    npm --prefix web run build      # Vite production build of the frontend

See [bench/RESULTS.md](bench/RESULTS.md) for the historical v2 Node baseline numbers that the Rust
version was measured against during planning.

### Rust rewrite notes (v3.0.0)

- Workspace crates: `rps-pkg` (PKG/SFO parser), `rps-core` (models/scan/caches), `rps-config`,
  `rps-ps4` (RPI HTTP client), `rps-ps5` + `rps-goldhen` (TCP JSON clients), `rps-server` (axum file
  server with Range/CORS/icon cache), `rps-queue` (processing center, polling, Queue Scanner,
  persistence), `rps-net` (HB Store / GitHub release / direct download / network interfaces), and
  `src-tauri` (Tauri 2 desktop shell).
- Frontend lives in `web/` (Vue 3 + Vite + Pinia + Element Plus), keeping the old pages, layout,
  themes and en / zh-CN translations.
- Real PS4/PS5 hardware is not available in CI: run the manual smoke checklist in the design spec
  (`docs/ryugi/specs/2026-12-16-rust-rewrite-design.md`) before releasing.

![PS4 Package Sender Main Application Windows](https://github.com/Gkiokan/ps4-remote-pkg-sender/blob/master/screenshot.jpg)

[![Full Changelog](https://img.shields.io/badge/Checkout%20-All%20Changelogs-yellow)](Changelog.md)

[![Troubleshooting Guide](https://img.shields.io/badge/Checkout%20-Troubleshooting%20Guide-brightgreen)](Troubleshoot.md)

## New features in v2.*
The refactored Version provides a better GUI and technicall more ordered features.  
- [x] Configure your server with your base path  
- [x] Prepare Custom Server Configuration (build-in express, apache, nginx, custom, ...)  
- [x] Controll the Server application by click and have it running in the background  
- [x] Closing windows doesn't stop the Server but stops if you quit the application.   
- [x] Show a list of all Server side listed PKG's  
- [x] Miscs download link to flatZ PS4 Remote Package Installer homebrew  
- [x] Extended Menu and Tray Icon  
- [x] Separate Server Window (Logs, Server Routes, Controls)  
- [x] Separate PS4 API Logs Window  
- [x] Catch any possible Error on Request or Response with the RPI on your PS4  
- [x] Scan base path (deep scan support) directory for fPKG's and serve them with the server  
- [x] Search for titles through your found files    
- [x] Add Served files to your Queue and install them on your PS4  
- [x] Processing Center reflects any status changes in your server list, too     
- [x] Set custom timeout and update interval with a slider  
- [x] Added Seperate Changelog file and Troubleshooting Guide
- [x] Add a FAQ and Troubleshooting Area  
- [x] Configuration values for timeout and heartbeat  
- [x] Implement HB Store and direct install fPKG's  
- [x] Queue Scanner (start next file in the queue after one is finished)  
- [x] Scroll To Top  
- [x] Auto update checker for latest release version 
- [x] Bulk Action for adding to Queue
- [x] Simplified Chinese (简体中文) interface language (Settings -> Language)

## ToDo's for the future (Comming into v2.10+)
- [x] Drag & Drop files and folders 
- [x] RPSV2 API Service for dynamic configurations
- [x] Add PS5 Support (v2.10.4)
- [x] Add Queue Scanner Bulk Request Support for PS5  (v2.10.4)
- [x] SFO Header Reader Implementation (WIP v2.11+)
- [x] Preview Game title covers   (WIP v2.11+)
- [x] Read CUSA from file hex values instead of title  (WIP v2.11+)
- [x] Install via GoldHEN embedded RPI (WIP v2.11+)
- [ ] Context Menu on Processing Center  
- [ ] Group PKG's by TitleID and Type (Base, Update, DLC)  
- [ ] One click to install all Group based PKG (send all PKGs from TitleID X)  
- [ ] Add Translations though RPSV2 API
- [ ] Search your PS4 automatically in the current network  
- [ ] Implement Auto-updater  
- [ ] Import / Export Configuration  
- [ ] Serve as global Server Host and provide Server Files over Internet   
- [ ] Show files from Hosts / Users
- [ ] Save PS4 (local, wlan, wan, internet) and make them chooseable  
- [ ] Chrome Extension for external usage  
- [ ] GoldHen Cheats Manager  
- [ ] Integrated FTP Client  

## How To  
So there you have it. How can you use it?  

### on PS4
1.) Start HEN v1.8+ / latest GoldHEN  
2.) Start flatZ Remote Package Installer  

### on PC  
1.) Start PS4 Package Sender V2   
2.) Switch to Config and select your Networkinterface (IP Adress)  
    2.1) Choose a Server Port if necessary and apply or restart the server  
3.) Choose your base path where your files are settled  
4.) Switch to Server and add your files to the queue (Processing Center)  
5.) Start your install process with any of your files.  

## Troubleshooting  
Your PS4 and PC have to be on the same Network.  
If you have connection issues, check your Router or Firewall.  
If you get timeout, RPI is not running on your PS4 or PS4 IP Adress is wrong or timeout to low.   
If you get Playstation not available error, check RPI on PS4 and restart it.  
If you get the White Screen of Dead, use the unpacked version.  
If you think there is an issue, please report it.  
[Checkout the full Troubleshooting Guide](Troubleshoot.md)

## Credits
Thanks to flatz, Specter, xvortex, and all initial developers for their efford on the scene.  
Thanks to my primary testers CyB1K, mtnjustme, Masamune3210, hypermist.  
Thanks to Sam Daniel for the first full fledged Tutorial on windows and mac.  
Thanks to the awesome community and everyone else on their feedback that I am missing here.  
Mega thanks to my wife having patience while I develop this awesome tool.  

## Support  
If you want to Support me and my development, you can do this here.  
That high quality application development is done in my free time and takes much effort.  
There are so many nice features that are on my todo (black)-list that are not done yet.  
I'd like to invest more time into this Tool and provide you one of the best Tools ever.  

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/M4M082WK8)

## Disclaimer
This tool is a Proof of Concept (PoC) on my skills and also part of educational process.  
The PS4 name and PS Logo are trademarks of their respective owners.  
Exclusive approval request to Sony has been made. Until then the fair-use rule comes into effect.   
If there is any law issue, please report that to me directly, I will take immediately action.  

Made with passion and love.  :heart:
