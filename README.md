<div align="center">

![qboy_logo](./assets/qboy_logo.png)

qewer33's very own Game Boy emulator, written in Rust.

</div>

![screenshot](./assets/screenshot.png)

Currently it's still in WIP but the CPU and PPU are both basically finished. It can run quite a few games! The APU isn't implemented yet so audio doesn't work. Some MBCs and MBC features (like RTC or backup) also aren't implemented yet.

There are two Rust crates in the source. `qboy-core` is the completely platform independent and self contained emulator core. `qboy-desktop` is the reference desktop frontend implemented with egui, it has integrated debugging capabilities (such as a trace viewer and memory map). I'm also planning to implement a web frontend after the core is done. 

### Building

Build & run the desktop frontend with (from the repo root):

```sh
cargo run -p qboy-desktop --release
```

### Resources & Credits

- Awesome logo 3D model from: https://d20lowpoly.com/167/
- Pan Docs: https://gbdev.io/pandocs/About.html
  - "The single most comprehensive technical reference to Game Boy", I used it as a guide & reference for my implementation. It was especially helpful while implementing the PPU and cartridge MBCs along with structuring the general emulator architecture.
- gbops Game Boy opcode table: https://izik1.github.io/gbops/
  - This table was incredibly useful while implementing the CPU as a map of the DMG-CPU ISA with opcodes & timings.
- gbz80(7) Game Boy CPU instruction reference: https://rgbds.gbdev.io/docs/master/gbz80.7
  - The gbz80(7) docs were helpful while implementing the CPU for understanding exactly what each instruction did, which the pan Docs & the opcode table lacked. [I even ended up contributing to it!](https://github.com/gbdev/rgbds/pull/2254)
- Blargg's test ROMs: https://github.com/retrio/gb-test-roms
  - This set of test ROMs were really helpful while implementing the CPU as they allowed me to test the behaviour of the instructions without having to write any manual tests.
- gameboy-doctor: https://github.com/robert/gameboy-doctor
  - gameboy-doctor was an invaluable debugging tool while implementing the CPU, it saved me hours of debugging by showing exactly where my emulator failed against Blargg's test ROMs plenty of times.

100% human made slop, no AI code. Also Nintendo PLEASE don't sue me...
