# Tello Pilot

A client for the **DJI/Ryze Tello** drone on **Windows, macOS, Linux, Android and iOS**. It speaks the drone's own app protocol, implemented from scratch, with no Tello libraries.

![Flight screen](docs/flight.png)

- Opens straight into the flight screen and **connects by itself** as soon as your computer or phone joins the drone's Wi-Fi; if the link drops, it reconnects on its own
- Live video (H.264 decoded on the GPU through WebCodecs)
- HUD with artificial horizon, altitude, speed, heading, battery and signal
- **Touch** and **mouse** (on-screen sticks), **keyboard** and **Xbox controller** (with rumble)
- On phones: a landscape layout with big take off/land, photo and record buttons
- Everything the official app does: Throw & Go, palm landing, 8-direction flips, EZ Shots (360°, Circle, Up & Away), Bounce mode, fast mode and 5 MP photos
- MP4 video recording
- Safety: hold-to-take-off, beginner mode, height limit, auto landing on low battery, an emergency stop that's always on screen
- Black box: a log of every packet, exportable for troubleshooting

## Download

Get the latest version from the **[Releases](../../releases/latest)** page:

| Platform | File |
|---|---|
| Windows 10/11 | `Tello-Pilot_x.y.z_windows_x64-setup.exe` |
| macOS 11+ (Intel and Apple Silicon) | `Tello-Pilot_x.y.z_macos_universal.dmg` |
| Linux | `Tello-Pilot_x.y.z_linux_amd64.AppImage` or `.deb` |
| Android 7+ | `Tello-Pilot_x.y.z_android_universal.apk` |
| iOS 16.4+ | `Tello-Pilot_x.y.z_ios_unsigned.ipa` |

`tello-cli` (a terminal connection check) is attached for Windows, macOS and Linux too, and `SHA256SUMS.txt` has the checksums of every file.

### Installing

None of the installers carry a paid signature, so each system asks for confirmation the first time.

- **Windows:** SmartScreen may warn you. Click **More info → Run anyway**. The installer asks for administrator rights to add a Firewall rule: without it, Windows blocks telemetry and video because it treats the Tello network as "Public".
- **macOS:** drag the app to **Applications**. The first time, right-click the app → **Open**. On macOS 15 or newer, go to **System Settings → Privacy & Security → Open Anyway**.
- **Linux:** the AppImage runs as is (`chmod +x Tello-Pilot_*.AppImage`). Install the `.deb` with `sudo apt install ./Tello-Pilot_*.deb`. See the [known limitations](#known-limitations) about video.
- **Android:** open the APK and allow installing from "unknown sources". On Android 17 or newer, allow **Nearby devices** when the app asks: it's the local network permission, and without it the system blocks all traffic to the drone. When you join the drone's Wi-Fi and Android warns that the network has no internet, choose to **stay connected**.
- **iOS** (no App Store): install the `.ipa` with [Sideloadly](https://sideloadly.io) (Windows/macOS) or [AltStore](https://altstore.io), using your Apple ID. Then, on the iPhone:
  1. turn on **Settings → Privacy & Security → Developer Mode**;
  2. trust your Apple ID in **Settings → General → VPN & Device Management**;
  3. on the first connection, allow **Local Network** access.

  With a free Apple ID the app has to be reinstalled every **7 days** (AltStore renews it for you).

## First test: a check without taking off

Before flying, run `tello-cli.exe` with the drone on and the computer on the `TELLO-XXXXXX` Wi-Fi:

```
tello-cli.exe
```

It **never takes off**. The program:

1. checks that the computer is on the drone's network;
2. connects and shows the firmware version;
3. shows telemetry for 10 s (battery, height, Wi-Fi, light, attitude);
4. records 10 s of video to `tello-video-YYYYMMDD-HHMMSS.mp4`;
5. saves the log `tello-log-YYYYMMDD-HHMMSS.jsonl`.

At the end there's an `[ok]` / `[fail]` summary for each step. If something fails, the log file shows exactly what was sent and received.

Options: `--ip`, `--seconds`, `--out <folder>`, `--no-pause`.

## Using the app

1. Turn the drone on.
2. Open Tello Pilot and join the drone's Wi-Fi (`TELLO-XXXXXX`) on the computer or phone, in any order. The app waits on the flight screen and connects by itself as soon as it's on that network; video starts on its own.
3. To take off, **hold** the "Hold to take off" button for 1 second.

![Waiting for the drone](docs/searching.png)

While it waits, the app tells you what's missing: joining the drone's Wi-Fi, or, if the drone doesn't answer, what to check (drone on, official app closed, Local Network on iOS, Nearby devices on Android).

On phones, the screen stays in landscape and the sticks sit in the bottom corners. Take off/land and hover are on the left; photo and record on the right. The ☰ button opens the other commands (flips, EZ Shots, modes).

![Phone layout](docs/phone.png)

### Controls

| Action | Mouse / touch | Keyboard | Xbox controller |
|---|---|---|---|
| Up/down · turn | Left stick | W/S · A/D | Left stick |
| Forward/back · sideways | Right stick | Arrows | Right stick |
| Take off | Hold the button | Hold T | Hold Menu |
| Land | Land button | L | Menu (in the air) |
| Hover | Hover button | Space | B |
| Photo | Photo button | P | A |
| Record video | Record button | R | X |
| Flips | 8D pad | — | LB + D-pad (two directions = diagonal) |
| Throw & Go / palm landing | Buttons | — | RB |
| Fast mode | Switch | — | Y |
| **Emergency stop** (cuts the motors) | Red button | Esc twice | View + Menu |

The mapping follows **mode 2** (the official app's). In Settings you can switch to mode 1, tune the dead zone and expo, and invert forward/back.

### Safety

- **Beginner mode** (on by default): sticks limited to 40% and a 3 m height limit.
- **Auto landing** when the battery reaches 10% (configurable), with warnings at 20% and 15% and controller rumble.
- If the controller disconnects, the window loses focus, the app goes to the background or stops sending commands, the sticks return to center and the drone **hovers**.
- The screen doesn't dim or lock while the drone is connected.
- Closing the app while the drone is flying asks you to land first.
- Flips are disabled below 50% battery, because the drone itself refuses them.

### Stability

The drone's own flight controller keeps it in the air, using its IMU, the downward camera and the distance sensor. The app helps from this side: it tells you when the environment gets in the way and takes care of the link.

- **Flight condition warnings.** Each warning shows up as a tag at the top of the screen while the condition lasts (and only after it has held for 3 s):
  - **Low light**: the downward camera needs light and a textured floor; without them the drone drifts.
  - **Strong wind**, detected by the drone itself.
  - **Weak Wi-Fi**, below 30%.
  - **Above 6 m**: the downward camera can no longer see the ground.
- **Adaptive video quality** (on by default). The app measures lost video packets. If loss stays above 5% for 2 s, it lowers the drone's bitrate one step, down to 1 Mbps; after 15 s without loss it goes back up to the ceiling chosen in **Settings → Video**. On every loss the app also asks for a keyframe right away, so the picture recovers quickly. The drone's levels are 1, 1.5, 2, 3 and 4 Mbps.
- **Automatic connection and reconnection.** The app looks for the drone from the moment it opens: off the drone's Wi-Fi it sends nothing and just checks the network every second; on it, it keeps retrying the handshake until the drone answers. If telemetry disappears for 5 s mid-session, it rebuilds the connection from scratch (new sockets and handshake) the same way, and the top of the screen shows "Reconnecting… (attempt N)". When it's back, it turns video and fast mode on again as they were. Without commands for about 15 s the Tello lands by itself, which is why reconnection starts early. While there's no link, commands are refused.
- **Flight report.** From takeoff to landing, the app keeps one sample per second of battery, height, Wi-Fi and video loss, plus the warnings and when each condition was active. On landing it saves a `flight-<date>-<time>.html` in the logs folder, with a summary, charts, a timeline and the **possible causes** of instability (low light, wind, weak signal, video losing packets, battery, dropped links). On a computer, the end-of-flight notice has an **Open report** button; on a phone, open the file from the logs folder (table below). The file needs no internet: it opens in any browser.
- **IMU calibration**, in **Settings → IMU calibration**. Use it when the drone drifts even in good light without wind, or after a crash. With the propellers off and the drone on the floor, tap **Calibrate** and turn the drone through the 6 positions (level, upside down, on each side, nose up and nose down), holding each one until the counter moves on. At the end, turn the drone off and on. The command is refused while flying.
- **Center of gravity calibration** (**experimental**), in **Settings → Center of gravity**. For a drone that always pulls to the same side while hovering, even with the IMU calibrated. The command (`0x1054` with value 1) only appears in community documentation, with no known tests; so the app only sends it with the drone hovering below 1.5 m, the sticks released and no wind detected, asks for confirmation, and writes everything the drone replies to the black box. Do it indoors, with room around the drone and a finger on the emergency button.

### AI (experimental)

In **Settings → AI**, the app recognizes people, cars and other things in the video with [MediaPipe](https://ai.google.dev/edge/mediapipe/solutions/vision/object_detector)'s object detector (EfficientDet-Lite0 model) and follows whatever you pick. With gestures on, MediaPipe's [gesture recognizer](https://ai.google.dev/edge/mediapipe/solutions/vision/gesture_recognizer) reads your hand. It's off by default.

- **All on the device.** The engine and the model ship inside the app, and analysis runs in a worker without freezing the interface. Nothing needs internet (there's none on the drone's Wi-Fi anyway). MediaPipe tries to send usage metrics to Google; the app blocks that and any other network access from the AI.
- **Performance.** A visual tracker (a MOSSE correlation filter written for the app) follows the target on every frame, up to 30 per second, in a few milliseconds. The detector runs every so often to correct size and drift, on a copy of the frame scaled down to 480 px wide. The app tries the GPU and falls back to the CPU if it fails or is slow (without a graphics card the GPU is emulated and about ten times slower). The status shows in Settings, for example "Ready · CPU · 18 analyses/s · 5 ms".
- **Fast turns.** When the drone turns, everything in the picture moves together, much faster than the target. The app measures that turn on each frame from the whole image (phase correlation, about 2 ms) and the tracker looks for the target where the turn took it. If the target vanishes in a blur, the box keeps moving with the image and locks on again when the turn slows down. DJI does the same with the IMU and the gimbal; the Tello has no gimbal and its telemetry doesn't arrive in sync with the video, so the measurement comes from the frame itself.
- **Model limits.** The detector knows person, bicycle, car, motorcycle, bus, truck, boat, dog, cat, horse and ball. Anything else can be marked by hand, but then only the visual tracker follows it, and it gets lost with big changes in appearance or if the target stays hidden for long. It works best in good light with the whole target in the picture (a person about 2 to 4 m away).
- **Size.** The engine and the two models add about 26 MB to the app (14 MB compressed). The universal Android APK carries a copy of the app for each processor type, so there they weigh three times as much.

#### Follow

Press **F** or the **Follow** button (sidebar; on phones, the quick buttons). Whatever can be followed shows up in gray boxes, with its name: tap one, or drag from corner to corner around whatever you want. If the detector recognizes what's inside the area, it uses that name; otherwise it becomes "Object". **F** again cancels.

On the ground, the target stays locked and the box follows it, so you can check before taking off ("Target locked: Car · take off to follow"). In the air, the drone turns to keep the target in the middle of the picture and moves forward or back to keep the distance it had when following started. Altitude stays with you.

- **To turn it on:** AI ready, drone connected and video on. If something is missing, the app says what.
- **Fast, but limited.** The controller makes up for the video delay (200 to 300 ms) by aiming where the target should be, not where it appears. The AI uses at most 60% of yaw, 35% of forward and 40% of backward, on top of the app's own limits (beginner mode, height limit). In the drone's fast mode, all of that is halved. If the target touches the bottom edge of the picture (too close), the drone can only back off.
- **Cars, only slowly.** The Tello reaches about 8 m/s in fast mode and its Wi-Fi reaches about 100 m: you can follow a car driving slowly in an empty parking lot, not on the street.
- **When in doubt, it hovers.** If the target disappears, the drone stays still and "Target lost (Person): hovering" shows up. If it reappears near where it vanished and at the same size, following carries on by itself.
- **It turns itself off**, with a notice and the reason: any touch on the controls (keyboard, controller, on-screen sticks), Space, land or emergency, the drone on the ground, link or signal lost, video off, window out of focus or app in the background, target gone for 15 s, or fewer than 10 analyses per second for 3 s. Every on and off is written to the black box.

#### Gestures

Press **G** or the **Gestures** button and face the drone from about 2 to 3 m, with your hand clearly visible.

| Gesture | What it does |
|---|---|
| **V sign** (peace), held still for half a second | Counts down 3 s on screen and takes the photo. There's time to lower your hand and pose. Another photo only after 5 s, with a new V. |
| **Open palm**, with the drone in the air | Guides the drone: where your hand is when you open the palm becomes the center. Raise or lower your hand and the drone climbs or descends; move it sideways and the drone goes that way. Bring your hand back to the starting point and it stops. |
| **Fist** | Stops everything: the guiding, the photo countdown and following. The drone hovers. |

- **Who's in charge** is the person being followed or, without following, the largest person near the center of the picture. With follow on, the hand takes care of altitude and sideways, and following keeps yaw and distance; moving your hand sideways makes the drone circle around you.
- **The hand has a light touch.** The AI uses at most 30% of climb and 25% of sideways, measures the hand relative to the body (the drone moving doesn't turn into a command) and won't go below 50 cm from the ground. No gesture takes off or lands.
- **When in doubt, it hovers.** A gesture only counts after repeating for about 0.3 s. Without the hand for a moment, the drone stays still; without the hand for 0.3 s, the guide lets go and you have to open your palm again.
- **Manual control beats everything.** Any touch on the controls, Space, land or emergency releases the guide and cancels the photo. Gestures stay on, and guiding only comes back after you close or lower your hand and open the palm again. They turn themselves off in the same situations as follow (link, video, focus).
- **Cost.** The hand recognizer only loads when you turn gestures on, and runs on a crop of the person's upper body taken from the full-resolution frame, alternating with the detector.

### Where files go

| Type | Windows, macOS and Linux | Android | iOS |
|---|---|---|---|
| 5 MP photos | `Pictures/Tello Pilot` | Gallery, `Pictures/Tello Pilot` folder | **Files** app → Tello Pilot → `Photos` |
| Recorded videos (MP4) | `Videos/Tello Pilot` | Gallery, `Movies/Tello Pilot` folder | **Files** app → Tello Pilot → `Videos` |
| Exported logs and flight reports | `Documents/Tello Pilot/logs` | `Documents/Tello Pilot` | **Files** app → Tello Pilot → `Logs` |

On Android 10 or older, everything stays in the app's folder (`Android/data/io.github.kaikoaugustin.tellopilot/files/Documents`).

## Troubleshooting

| Symptom | Likely cause |
|---|---|
| Stays on "Join the drone's Wi-Fi" | The computer/phone isn't on the drone's Wi-Fi, or it dropped it. On Android, make sure it kept the drone's Wi-Fi even "without internet"; turning mobile data off helps. |
| "The drone isn't answering" | The drone is off, or the official app is open on a phone. |
| Doesn't connect on iPhone | In **Settings → Tello Pilot**, turn on **Local Network**. |
| Doesn't connect on Android | On Android 17+, allow **Nearby devices** in **Settings → Apps → Tello Pilot → Permissions**. |
| Doesn't connect after using an SDK app or script | Turn the drone off and on: after receiving SDK text commands it may stay in that mode until it restarts. |
| Connects, but no telemetry/video | Windows Firewall blocking the public network. Reinstall as administrator or allow Tello Pilot in **Windows Security → Firewall → Allow an app** (tick *Public networks*). |
| A button is greyed out | The drone isn't connected yet, or the command needs the drone in the air (or on the ground). Hover over it to see why. |

For any problem, open the **black box** (bug icon) and use **Export log**.

## Known limitations

- **Linux:** video depends on WebKitGTK having H.264 in WebCodecs, which varies by distro. Install `gstreamer1.0-libav` and `gstreamer1.0-plugins-bad`; if there's still no video, the rest of the app (telemetry, sticks, commands) works normally.
- **Android:** the WebView doesn't expose the Gamepad API, so the Xbox controller doesn't work on Android yet (use the on-screen sticks). On iOS the controller works.
- **iOS:** without an Apple Developer account there's no App Store or TestFlight, and an app installed with a free Apple ID expires after 7 days.
- **macOS:** the app isn't notarized by Apple (see [Installing](#installing)).

## Versions and releases

Every commit to `main` produces a release automatically (`.github/workflows/release.yml`):

1. the version is computed from the commits since the last `vX.Y.Z` tag;
2. if `main` allows it, a `chore(release): vX.Y.Z` commit updates the version in the files and in `CHANGELOG.md`;
3. the installers for all 5 platforms are built (`.github/workflows/build.yml`, which also runs on every PR);
4. the tag and the release are published with the changelog and the files.

How the version goes up:

| Commit message | Example | Bump |
|---|---|---|
| `feat: ...` or `[minor]` anywhere | `iOS support [minor]` | 0.1.0 → 0.2.0 |
| `type!: ...`, `BREAKING CHANGE` in the body, or `[major]` | `feat!: new protocol` | 0.1.0 → 1.0.0 |
| anything else | `Fix the video` | 0.1.0 → 0.1.1 |

You can also pick the bump in **Actions → Release → Run workflow**, or set the version by hand with `node scripts/release/version.mjs set X.Y.Z` (it's honored if it's higher than the last tag).

### One-time setup

**Android key (required to update an installed app).** Android only accepts an update signed with the same key. Generate the key once and keep the `.jks` file and the passwords somewhere safe: without them, anyone who already has the app must uninstall it to install a new version.

```powershell
# keytool comes with Java (JDK) or with Android Studio (jbr\bin folder).
keytool -genkeypair -v -keystore tello-pilot.jks -alias tello-pilot -keyalg RSA -keysize 2048 -validity 10000

# Convert to base64 and copy to the clipboard (PowerShell):
[Convert]::ToBase64String([IO.File]::ReadAllBytes("tello-pilot.jks")) | Set-Clipboard
# On Linux: base64 -w0 tello-pilot.jks · on macOS: base64 -i tello-pilot.jks
```

Under **Settings → Secrets and variables → Actions → New repository secret**, add:

| Secret | Value |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | the base64 of the `.jks` |
| `ANDROID_KEYSTORE_PASSWORD` | the keystore password |
| `ANDROID_KEY_ALIAS` | `tello-pilot` (the `-alias` used above) |
| `ANDROID_KEY_PASSWORD` | the key password (repeat it if it's the same as the keystore's) |

Without these secrets the APK is signed with a temporary key (the build warns about it), which can't update an installed app.

**Automatic version commit (optional).** `main` has a ruleset that rejects direct pushes, including from Actions. Without any setup, releases still come out, but the repository files and `CHANGELOG.md` stay at the previous version (the version is only applied in the build). To get the version commit into `main`:

1. create a *fine-grained* token (**Settings → Developer settings → Personal access tokens**) with access to this repository and **Contents: Read and write** permission;
2. add it as the `RELEASE_TOKEN` secret;
3. in the `main` ruleset (**Settings → Rules → Rulesets**), add **Repository admin** to the *Bypass list*.

## Development

Requirements: Rust (stable), Node.js 22. On Linux, the Tauri dependencies too (`libwebkit2gtk-4.1-dev` and friends). For Android: Android Studio (SDK and NDK) and Java 17+. For iOS: macOS with Xcode and `xcodegen`.

```bash
npm install

cargo test -p tello-core -p tello-sim -p tello-cli   # tests (unit + integration against the simulator)
npm run check                                         # interface type check
npm run test:unit                                     # interface unit tests
npm run test:scripts                                  # version script tests

npm run dev          # just the interface, in the browser, with a simulated backend
npx tauri dev        # the full app
cargo run -p tello-sim                                # Tello simulator on 127.0.0.1
cargo run -p tello-cli -- --ip 127.0.0.1              # connection check against the simulator

npx tauri android init && npx tauri android dev        # Android (device or emulator)
npx tauri ios init && npx tauri ios dev                # iOS (macOS only)
```

In the browser, run `npm run dev` and open `http://localhost:5173/?mobile=1` (or `?mobile=ios`) to simulate the app on a phone. `?search=wifi` and `?search=drone` show the waiting screens (off the drone's Wi-Fi, and drone not answering). The native projects generated in `src-tauri/gen` aren't committed: the native code lives in the `crates/tauri-plugin-tello-mobile` plugin.

To fly the simulator from the app, open **Settings → Connection** and choose **Use the simulator** (address `127.0.0.1`). It sends test video, telemetry and photos.

### Layout

```
crates/tello-core   app protocol, automatic connection, video, MP4 recording, safety, black box, flight report
crates/tello-sim    drone simulator + integration tests
crates/tello-cli    connection check
crates/tauri-plugin-tello-mobile
                    native phone tweaks (Kotlin and Swift): Wi-Fi without internet, screen on, landscape
src-tauri           app: bridge between the core and the interface, per-platform configuration
ui                  interface (Svelte 5 + TypeScript)
scripts/release     automatic versioning and changelog
```

### Dependencies

The heart of the project is written by hand: the Tello protocol, CRCs, video assembly, the SPS parser, the MP4 writer and the AI's visual tracker. Big infrastructure comes ready-made: video decoding (WebCodecs, from the system), controllers (Gamepad API), window and installer (Tauri), interface (Svelte), serialization (serde) and object detection for the AI (MediaPipe).

### Protocol

The official app's binary protocol: `0xCC` packets with CRC-8/CRC-16 to `192.168.10.1:8889`, a `conn_req:` handshake that announces the local video port (6038), sticks at 50 Hz, flight telemetry (0x56), attitude from the IMU log (0x1051) and photo transfer (0x62/0x63/0x64). The format comes from public community documentation. The CRCs have been validated against a real published packet; the remaining details get confirmed with the logs from the first flights (black box).

## Next steps

- Xbox controller on Android (a native bridge for controller events)
- Publishing on the App Store / TestFlight and the Play Store (needs developer accounts)

## License

GPL-3.0. Icons from [Lucide](https://lucide.dev) (ISC license). [MediaPipe](https://github.com/google-ai-edge/mediapipe) engine, EfficientDet-Lite0 model and gesture recognizer (Apache-2.0 license, see `ui/src/ai/LICENSE-mediapipe.txt` and `ui/src/ai/models/README.md`).
