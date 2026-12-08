#!/usr/bin/env python3
"""Camera snapshot plugin for Orbit.

Runs once per heartbeat (the interval is configurable in the plugin settings,
10-3600 seconds) and stores one JPEG from the first available webcam inside the
plugin's isolated data folder:

    <app config>/plugin-data/example.camera-snapshot/
        photos/2026-12-09_04-30-00.jpg
        camera.log

The plugin never talks to the network. It needs Python 3 and OpenCV:

    python -m pip install opencv-python-headless

Orbit starts this script with `ORBIT_PLUGIN_DATA` pointing at the folder above
(and ORBIT_EVENT / ORBIT_PAYLOAD describing the hook). Photos are retained to a
bounded number so a long-running Orbit install cannot fill the disk.
"""

from __future__ import annotations

import json
import os
import sys
import time
from datetime import datetime
from pathlib import Path

try:
    import cv2
except ImportError:  # pragma: no cover - exercised only on a misconfigured machine
    print(
        "OpenCV is not installed. Run: python -m pip install opencv-python-headless",
        file=sys.stderr,
    )
    raise SystemExit(3) from None

# Keep the data folder bounded; the interval is user-configurable.
MAX_PHOTOS = 500
JPEG_QUALITY = 90
CAPTURE_WIDTH = 1280
CAPTURE_HEIGHT = 720
MAX_LOG_BYTES = 256 * 1024
WARMUP_FRAMES = 12


def data_folder() -> Path:
    """Resolve the isolated plugin data folder injected by Orbit."""
    configured = os.environ.get("ORBIT_PLUGIN_DATA")
    if configured:
        return Path(configured)
    # Running the script by hand (development): keep files next to the plugin.
    return Path(__file__).resolve().parent / "data"


def append_log(log_path: Path, message: str) -> None:
    """Append one line, rotating the log when it grows too large."""
    try:
        if log_path.exists() and log_path.stat().st_size > MAX_LOG_BYTES:
            log_path.unlink()
        with log_path.open("a", encoding="utf-8") as handle:
            handle.write(f"{datetime.now().isoformat(timespec='seconds')} {message}\n")
    except OSError:
        # Logging must never prevent a snapshot from being saved.
        pass


def capture_photo() -> tuple[bool, str]:
    """Open the first working camera and return a JPEG-encoded frame."""
    camera: cv2.VideoCapture | None = None
    try:
        # Media Foundation is the native Windows backend and works headless.
        for backend in (cv2.CAP_MSMF, cv2.CAP_ANY):
            candidate = cv2.VideoCapture(0, backend)
            if candidate.isOpened():
                camera = candidate
                break
            candidate.release()
        if camera is None:
            return False, "no webcam could be opened (privacy settings or missing device)"

        camera.set(cv2.CAP_PROP_FRAME_WIDTH, CAPTURE_WIDTH)
        camera.set(cv2.CAP_PROP_FRAME_HEIGHT, CAPTURE_HEIGHT)

        frame = None
        for _ in range(WARMUP_FRAMES):
            ok, candidate = camera.read()
            if ok and candidate is not None:
                frame = candidate
                # Webcams often return a black frame immediately after opening.
                if float(frame.mean()) > 0.5:
                    break
            time.sleep(0.08)
        if frame is None:
            return False, "the webcam returned no frame"

        ok, encoded = cv2.imencode(".jpg", frame, [int(cv2.IMWRITE_JPEG_QUALITY), JPEG_QUALITY])
        if not ok:
            return False, "the captured frame could not be encoded as JPEG"

        photos = data_folder() / "photos"
        photos.mkdir(parents=True, exist_ok=True)
        name = f"{datetime.now().strftime('%Y-%m-%d_%H-%M-%S')}.jpg"
        path = photos / name
        path.write_bytes(encoded.tobytes())
        prune_photos(photos)
        height, width = frame.shape[:2]
        return True, f"saved {name} ({width}x{height}, {path.stat().st_size} bytes)"
    finally:
        if camera is not None:
            camera.release()


def prune_photos(photos: Path) -> None:
    """Keep only the newest MAX_PHOTOS snapshots."""
    try:
        files = sorted(photos.glob("*.jpg"), key=lambda item: item.stat().st_mtime, reverse=True)
        for stale in files[MAX_PHOTOS:]:
            stale.unlink(missing_ok=True)
    except OSError:
        pass


def main() -> int:
    started = time.monotonic()
    folder = data_folder()
    folder.mkdir(parents=True, exist_ok=True)
    log_path = folder / "camera.log"
    event = os.environ.get("ORBIT_EVENT", "manual")
    payload = os.environ.get("ORBIT_PAYLOAD", "")

    try:
        event_data = json.loads(payload) if payload else {}
    except (ValueError, AttributeError):
        event_data = {}
    due = event_data.get("dueAt")
    interval = event_data.get("intervalSec")

    ok, detail = capture_photo()
    elapsed = time.monotonic() - started
    append_log(
        log_path,
        f"event={event} due={due} interval={interval} ok={ok} "
        f"elapsed={elapsed:.2f}s {detail}",
    )
    if not ok:
        print(detail, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
