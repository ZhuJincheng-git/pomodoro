# Capture the Orbit window into a PNG for the documentation screenshots.
#
# The app uses a transparent, frameless window: the visible card is inset by the
# shadow gutter and has rounded corners. This script captures the whole window
# rectangle; `scripts/compose-screenshot.py` then crops the card, masks the
# corners and composites it onto a themed background.
#
# Usage (PowerShell):
#   ./scripts/capture-screenshot.ps1 -Output docs/assets/raw-timer.png
#   ./scripts/capture-screenshot.ps1 -Output docs/assets/raw-mini.png -LogicalWidth 240 -LogicalHeight 108 -Gutter 10
#
# The app must be running and visible.

param(
    [string] $ProcessName = 'pomodoro',
    [string] $Output = 'docs/assets/raw-window.png',
    [int] $LogicalWidth = 888,
    [int] $LogicalHeight = 708,
    [int] $Gutter = 14,
    [int] $WaitMs = 600
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

Add-Type @"
using System;
using System.Runtime.InteropServices;

public static class OrbitWin32
{
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int command);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern uint GetDpiForWindow(IntPtr hWnd);
}
"@

# Make this process per-monitor DPI aware before touching screen coordinates.
# A DPI-unaware process sees virtualised rectangles and CopyFromScreen returns a
# magnified crop of the window on scaled displays (e.g. 200%).
Add-Type @"
using System;
using System.Runtime.InteropServices;

public static class OrbitDpi
{
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);

    [DllImport("user32.dll")]
    public static extern bool SetProcessDPIAware();
}
"@

try {
    # DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
    [void][OrbitDpi]::SetProcessDpiAwarenessContext([IntPtr](-4))
}
catch {
    [void][OrbitDpi]::SetProcessDPIAware()
}

$process = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue |
    Where-Object { $_.MainWindowHandle -ne [IntPtr]::Zero } |
    Select-Object -First 1

if (-not $process) {
    throw "No visible $ProcessName window found. Start the app first."
}

$handle = $process.MainWindowHandle
[void][OrbitWin32]::ShowWindow($handle, 9) # SW_RESTORE
[void][OrbitWin32]::SetForegroundWindow($handle)
Start-Sleep -Milliseconds $WaitMs

$rect = New-Object OrbitWin32+RECT
if (-not [OrbitWin32]::GetWindowRect($handle, [ref] $rect)) {
    throw 'GetWindowRect failed.'
}

# Wait until the rectangle stops moving (the shell may fit/centre the window
# right after launch) so the capture never races a resize.
$previous = '{0},{1},{2},{3}' -f $rect.Left, $rect.Top, $rect.Right, $rect.Bottom
for ($attempt = 0; $attempt -lt 8; $attempt += 1) {
    Start-Sleep -Milliseconds 200
    $next = New-Object OrbitWin32+RECT
    if (-not [OrbitWin32]::GetWindowRect($handle, [ref] $next)) { break }
    $current = '{0},{1},{2},{3}' -f $next.Left, $next.Top, $next.Right, $next.Bottom
    if ($current -eq $previous) { break }
    $previous = $current
    $rect = $next
}

$width = $rect.Right - $rect.Left
$height = $rect.Bottom - $rect.Top
if ($width -le 0 -or $height -le 0) {
    throw "Window has no area ($width x $height)."
}

# Prefer the real device pixel ratio: the configured logical window may have been
# scaled down to fit the work area, so width / LogicalWidth is not reliable.
$dpi = [OrbitWin32]::GetDpiForWindow($handle)
if ($dpi -gt 0) {
    $scale = $dpi / 96.0
}
else {
    $scale = $width / $LogicalWidth
}
$inset = [Math]::Round($Gutter * $scale)
$cardWidth = [int]($width - 2 * $inset)
$cardHeight = [int]($height - 2 * $inset)
$cardX = [int]($rect.Left + $inset)
$cardY = [int]($rect.Top + $inset)

$bitmap = New-Object System.Drawing.Bitmap([int]$cardWidth, [int]$cardHeight)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
try {
    $graphics.CopyFromScreen($cardX, $cardY, 0, 0, $bitmap.Size)
    $directory = Split-Path -Parent $Output
    if ($directory -and -not (Test-Path $directory)) {
        New-Item -ItemType Directory -Force -Path $directory | Out-Null
    }
    $bitmap.Save($Output, [System.Drawing.Imaging.ImageFormat]::Png)
    Write-Host ("Captured {0} ({1}x{2}, scale {3:N2})" -f $Output, $cardWidth, $cardHeight, $scale)
}
finally {
    $graphics.Dispose()
    $bitmap.Dispose()
}
