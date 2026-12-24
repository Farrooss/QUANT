# To do

- [ ] **Blur selection for recordings** (planned, not built)
  - Open a finished clip, drag boxes over anything private and save a blurred copy. The original stays untouched and still shows everything.
  - One new file tool shared by the Windows and Linux apps. Each box covers the whole clip and does not follow movement. Offer a solid black box too, the safer choice for passwords and codes.
  - Shrink each box to a few large cells before enlarging it again, because a light blur can still be read. In an early FFmpeg trial, a box over the whole frame with a very wide extra blur let the original picture through with no error, so tests must check the saved frames.
- [ ] **Pull request to the original project** once the blur is built and tested. Leave this file out of it.
- [ ] **Stutter about every 15 seconds while in the tray** ([issue 9](https://github.com/noqter/QUANT/issues/9), Windows with AMD graphics)
  - Likeliest cause, not proven: the clip recorder, which starts by default and rebuilds itself after a display interruption. Testing needs a Windows PC with AMD graphics.
- [ ] **Bring the Linux version level with Windows** (gaps listed under Limits in [docs/linux.md](docs/linux.md); sizes are estimates)
  - Small: a tray icon, and upload limits in Limiter.
  - Medium: the Live Translator text floating above other windows.
  - Hard: a real extra display in Virtual Display (it only mirrors one now), and digital vibrance.
  - Display colour does not work on GNOME and KDE Wayland sessions.
  - Test the ready-made AppImage first and note what breaks, because the Linux build is a beta.
