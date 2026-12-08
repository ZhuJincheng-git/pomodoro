# Camera snapshot

An **external, executable** Orbit plugin: at the interval you choose it takes one
photo with the first available webcam and stores it in the plugin's private data
folder.

- Manifest: `kind: "utility"`, `runtime: "executable"`, entry `main.py`,
  interpreter `python`.
- Setting **间隔** (`interval_sec`): a `number` stepper, 10–3600 seconds
  (default 60). The heartbeat is `periodic` and its `intervalSetting` reads this
  value, so changing it in the plugin settings dialog takes effect after the next
  reload without editing the manifest.
- Each run captures a 1280×720 JPEG (quality 90) and appends one line to
  `camera.log` (including the actual `intervalSec`). The newest **500** photos
  are kept; older ones are deleted, so a permanently running app cannot fill the
  disk.

## Requirements

- Windows with a camera and camera access enabled for desktop apps
  (Settings → Privacy → Camera).
- Python 3 on `PATH`.
- OpenCV:

  ```powershell
  python -m pip install opencv-python-headless
  ```

## Install

1. Copy this folder into the Orbit plugin directory:
   `%APPDATA%\com.orbit.pomodoro\plugins\camera-snapshot\`
   (Plugins → Developers → Open plugin folder).
2. Restart Orbit.
3. In **Plugins**, enable **Camera snapshot** and confirm the security warning:
   the plugin runs Python code on your machine.
4. Open its gear dialog and set the desired interval in seconds. The first
   snapshot waits for the configured interval; changing the value reschedules
   the next snapshot from that moment.

Photos and the log live outside the plugin folder, in the isolated data folder:

```
%APPDATA%\com.orbit.pomodoro\plugin-data\example.camera-snapshot\
    camera.log
    photos\2026-12-09_04-30-00.jpg
```

The Windows camera indicator lights up while a snapshot is being taken; nothing
leaves the machine and no other files are touched.

## Manual test

```powershell
$env:ORBIT_PLUGIN_DATA = "$env:APPDATA\com.orbit.pomodoro\plugin-data\example.camera-snapshot"
$env:ORBIT_EVENT = "heartbeat"
$env:ORBIT_PAYLOAD = '{"dueAt":"2026-12-09T04:30:00Z","intervalSec":60}'
python main.py
```

A successful run prints nothing and writes one JPEG plus a log line. Common
failures (no camera, privacy blocked, `cv2` missing) are recorded in
`camera.log`.
