# QBıy

qewer33's very own Game Boy emulator, written in Rust.

![screenshot](./assets/screenshot.png)

Currently it's still in WIP but the CPU and PPU are both basically finished. It can run quite a few games! The APU isn't implemented yet so audio doesn't work. Some MBCs and MBC features (like RTC or backup) also aren't implemented yet.

There are two Rust crates in the source. `qboy-core` is the completely platform independent and self contained emulator core. `qboy-desktop` is the reference desktop frontend implemented with egui. I'm also planning to implement a web frontend after the core is done. 

100% human made slop, no AI code. Also Nintendo PLEASE don't sue me...
