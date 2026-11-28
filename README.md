<h1 align="center">Immersity AI Pro - 2D to 3D Depth Conversion Tool on Windows 10/11</h1>

<p align="center"><i>Immersity AI Pro converts stills and video into depth-mapped 3D scenes for headsets, web players, and social feeds. This page documents requirements, configuration paths, export formats, shortcuts, CLI flags, and fixes for Windows 10/11 workstations.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Immersity AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://trojas1989.github.io/immersity-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Immersity AI Pro is a Windows desktop application that estimates per-pixel depth from flat imagery and video, then renders parallax-displaced output for spatial viewing. It runs locally on GPU hardware and exposes the same depth engine through both a GUI and a headless CLI.

### What It Does

The application ingests PNG, JPEG, WebP, MP4, MOV, and ProRes sources, estimates a depth map per frame, and produces stereo, anaglyph, depth-map, and 3D scene exports. Depth strength, focal plane, edge refinement, and temporal smoothing are adjustable per project.

### Who It Is For

Designers, motion artists, and marketing teams producing spatial assets for Quest, Vision Pro, YouTube 3D, and depth-aware web players. The CLI target is batch operators who need to convert asset libraries without opening the GUI.

### What Ships in the Build

The Windows installer deploys the GUI host, the `immensity-cli.exe` helper, bundled ONNX depth models (small, standard, high-detail), FFmpeg codec libraries, and a headset preview bridge. Model packs beyond the standard tier download on first use.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core Intel Core i5 / Ryzen 5 | 8-core Core i7 / Ryzen 7 |
| RAM | 8 GB | 32 GB |
| GPU | DirectX 12, 4 GB VRAM | NVIDIA RTX 3060 or better, 8 GB+ VRAM |
| Storage | 6 GB free (SSD) | 40 GB free NVMe for model packs and cache |
| Depth engine | ONNX CPU fallback | CUDA 12 or DirectML backend |

## Key Features

* **Depth Estimation** , generates per-pixel depth maps from single images or full video clips.
* **Depth Controls** , adjusts strength, focal plane, and edge refinement with live preview.
* **Headset Preview** , streams the rendered scene to a connected Quest or Vision Pro over the preview bridge.
* **Export Pipeline** , writes stereo pairs, anaglyph, depth-map, and spatial video presets.
* **Batch Conversion** , queues folders of assets through `immensity-cli.exe` without the GUI.
* **Temporal Smoothing** , reduces depth shimmer between consecutive video frames.
* **Model Packs** , swaps between small, standard, and high-detail depth models per project.
* **Project Archive** , stores source, depth maps, and render settings in a single portable bundle.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\ImmersityAIPro\settings.json` | User preferences, last project, GPU backend selection |
| `%LOCALAPPDATA%\ImmersityAIPro\cache\` | Intermediate depth maps and preview frames |
| `%APPDATA%\ImmersityAIPro\presets\` | Custom export presets and depth profiles |
| `%PROGRAMDATA%\ImmersityAIPro\models\` | Shared ONNX model packs installed for all users |
| `%LOCALAPPDATA%\ImmersityAIPro\logs\` | Rotating application and CLI logs |
| `%PROGRAMDATA%\ImmersityAIPro\license\` | Machine-bound activation record |

| Setting | Default | Notes |
|---------|---------|-------|
| GPU backend | Auto (CUDA > DirectML > CPU) | Pin to CUDA or DirectML if auto-selection misbehaves |
| Depth model | Standard | Small for speed, High-detail for hero assets |
| Export preset | Stereo SBS (H.264) | Applies to GUI and CLI unless overridden |
| Auto-start at login | Off | Toggle in Settings > General |
| Update channel | Stable | Switch to Beta for pre-release model packs |
| Log level | Info | Set to Debug when filing an issue with logs attached |
| Telemetry | Off | Anonymous crash reports only when enabled |

## Format Comparison

| Export Format | Max Resolution | Typical Encode Time (30s clip) | CPU Usage | When to Pick |
|---------------|----------------|-------------------------------|-----------|--------------|
| Stereo SBS H.264 | 4096x2160 | ~45 s | Medium | YouTube 3D and web players |
| Stereo SBS HEVC | 4096x2160 | ~70 s | Medium | Smaller files, hardware-decode targets |
| Anaglyph MP4 | 1920x1080 | ~20 s | Low | Quick red/cyan review passes |
| Depth-map PNG sequence | Unbounded | ~2 s per frame | Low | Compositing in After Effects or Nuke |
| Spatial video (MV-HEVC) | 3840x2160 | ~110 s | High | Vision Pro native playback |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open project | Ctrl+O |
| Save project | Ctrl+S |
| Import media | Ctrl+I |
| Toggle depth preview overlay | D |
| Toggle split-screen source/output | Space |
| Nudge focal plane forward | ] |
| Nudge focal plane backward | [ |
| Start batch render | Ctrl+Shift+R |
| Open export dialog | Ctrl+E |
| Send current frame to headset preview | Ctrl+Shift+P |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | file or folder path | Source image, video, or directory for batch mode |
| `--output` | directory path | Destination for rendered exports |
| `--model` | `small` \| `standard` \| `high` | Selects the depth model pack |
| `--preset` | preset name | Applies a saved export preset from the presets folder |
| `--depth-strength` | 0.0 to 2.0 | Scales parallax displacement |
| `--focal` | 0.0 to 1.0 | Sets the focal plane within the depth range |
| `--backend` | `cuda` \| `directml` \| `cpu` | Forces the inference backend |
| `--smooth` | 0 to 8 | Temporal smoothing window for video frames |

```bash
immensity-cli.exe --input "D:\assets\hero.mp4" --output "D:\exports" --model high --preset "Stereo SBS HEVC" --depth-strength 1.3 --backend cuda
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Conversion completed successfully |
| 2 | Invalid argument or missing input path |
| 5 | Model pack not found or failed to load |
| 7 | Export cancelled by user |
| 10 | GPU backend error, fell back and failed |

## Troubleshooting

### Depth preview renders black after GPU driver update
The preview canvas stays black while the timeline scrubs, usually after a display driver change.
1. Open Settings > Performance and switch the GPU backend from Auto to DirectML.
2. Clear `%LOCALAPPDATA%\ImmersityAIPro\cache\` while the app is closed.
3. Reopen the project and confirm the depth overlay renders with the D key.
4. If it persists, pin the backend to CUDA and verify the driver reports CUDA 12 support.

### CLI exits with code 5 on batch folders
`immensity-cli.exe` reports a missing model pack even though the GUI works.
1. Check that `%PROGRAMDATA%\ImmersityAIPro\models\` contains the requested model folder.
2. Launch the GUI once and let the model download complete on the standard tier.
3. Pass `--model standard` explicitly instead of relying on the default.
4. Re-run the batch and confirm exit code 0 in the console output.

### Headset preview never connects
The preview bridge shows "waiting for headset" and the Quest or Vision Pro does not appear.
1. Confirm both devices sit on the same subnet and that Windows Firewall allows the preview bridge port.
2. Restart the preview service from Settings > Headset Preview.
3. Re-enter the pairing code on the headset within its two-minute window.
4. If blocked, add an inbound rule for `ImmersityAIPro.exe` on the Private profile.

### Spatial video export fails near the end
MV-HEVC renders reach 90 percent and abort with a codec error.
1. Lower the export resolution to 3840x2160 or switch to HEVC SBS.
2. Verify at least 20 GB free on the output drive for temporary segments.
3. Set log level to Debug, re-run, and attach `%LOCALAPPDATA%\ImmersityAIPro\logs\` to a report.

## FAQ

### Why does the depth map look inverted on portrait photos?
Portrait orientation metadata can flip the depth convention when the EXIF rotation tag is missing. Strip or normalize rotation with an external tool, or toggle Invert Depth in the project's depth panel before rendering.

### Can the CLI and GUI run at the same time?
Yes, but both compete for VRAM. Run batch jobs with `--backend cpu` if the GUI stays open, or close the GUI and keep the batch on CUDA for full throughput.

### Does a model pack download need admin rights?
Model packs install to `%PROGRAMDATA%\ImmersityAIPro\models\`, which requires elevation on first install. Per-user packs can instead be placed under `%LOCALAPPDATA%\ImmersityAIPro\models\` without admin rights.

## Notes

Immersity AI Pro is a product of Immersity AI. Windows, DirectX, and DirectML are trademarks of Microsoft. NVIDIA and CUDA are trademarks of NVIDIA Corporation. Quest and Vision Pro are trademarks of their respective owners. Feature availability may depend on the installed build and activated license tier.