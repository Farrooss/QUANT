# To do

## Done, still to be tried on real computers

- [x] **Blur selection for recordings:** the Blur area tool. Works on Linux in tests, still to be run on Windows.
- [x] **Stutter about every 15 seconds while in the tray** ([issue 9](https://github.com/noqter/QUANT/issues/9)): the clip recorder now reconnects after a display interruption instead of rebuilding itself. That is the likeliest cause, not a proven one. Still to be run on a Windows PC with AMD graphics.
- [x] **Linux: tray icon, and upload limits in Limiter.** Tested on Sway and a simulated network, still to be tried on Hyprland and a real network card.
- [x] **Linux: Live Translator text floating above other windows.** Tested on Sway, still to be tried on Hyprland and over a real game.
- [x] **Linux: a real extra display in Virtual Display.** Tested on virtual Hyprland, Sway, GNOME and KDE desktops, still to be tried with a real screen and phone. X11 can only mirror a monitor.
- [x] **Linux: digital vibrance, and Display colour on GNOME and KDE.** Tested on virtual desktops, still to be tried on a real screen. Vibrance is not possible on GNOME and Sway.
- [x] **Test the ready-made AppImage and note what breaks.** Version 1.24.0 runs. What it showed is below.

## Open

- [ ] **Pull requests to the original project.** Leave this file out of them. Branches are ready for the blur, the stutter fix, the floating translator, and the tray icon with upload limits. The display tools have none yet.
- [ ] **Faults found in the AppImage**
  - Clipping, Recording and Live OCR are cut off in a short window. Settings, Display colour and the phone tools scroll now.
  - The shortcut hint names `quant-linux --trigger`, which AppImage users do not have.
  - Voice Split downloads its model before it notices that ONNX Runtime is missing.
  - Result files get Czech names in English mode.
  - `--run` refuses relative paths, and `--run password` gives one character.
  - Without a desktop portal the file picker does nothing and says nothing.
