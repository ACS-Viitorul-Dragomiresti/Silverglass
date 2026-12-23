# Silverglass Radial Status — native implementation

This is a Sunbird native plugin for Discord Phoenix on Linux x86-64.

The avatar layout locator and GPUI style-writing approach are derived from PhoeCord:
https://github.com/Nanda070/phoecord

PhoeCord is GPL-3.0-or-later. The derivative native implementation is therefore
distributed under GPL-3.0-or-later. The required license text is included as
LICENSE-PhoeCord-GPL-3.0.txt.

The implementation uses Sunbird's own native plugin API and hook/unhook lifecycle;
it does not install PhoeCord's loader and does not add a second LD_PRELOAD layer.

The plugin is experimental until its CI package succeeds and it has been tested
against the user's running Discord Phoenix build. The WASM package is the child
workspace member at `radial-status/radial-status`; the native hook is built separately
from `radial-status/native`.
