use alloc::boxed::Box;

use crate::{
    apu::Apu, cartridge::Cartridge, joypad::Joypad, mem::Mem, ppu::Ppu, serial::Serial,
    timer::Timer,
};

#[derive(Clone, Copy)]
pub enum Interrupt {
    VBlank,
    Stat,
    Timer,
    Serial,
    Joypad,
}

/// the bus that acts as the main memory interface for the CPU.
/// owns peripherals
pub struct Bus {
    pub cartridge: Cartridge,
    pub ppu: Ppu,
    pub apu: Apu,
    pub serial: Serial,
    pub timer: Timer,
    pub joypad: Joypad,
    pub ie: u8,    // interrupt enable register
    pub iflag: u8, // interrupt flag register
    wram: Box<[u8; 0x2000]>,
    hram: Box<[u8; 0x7F]>,
    temp_io: [u8; 0x80], // temp IO register
    pending: u16,        // cycles passed but not yet given to the peripherals
    until_event: u16,    // cycles we can wait before a peripheral does something
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            cartridge: Cartridge::default(),
            ppu: Ppu::default(),
            apu: Apu::default(),
            serial: Serial::default(),
            timer: Timer::default(),
            joypad: Joypad::default(),
            wram: Box::new([0; 0x2000]),
            hram: Box::new([0; 0x7F]),
            ie: 0,
            iflag: 0,
            temp_io: [0; 0x80],
            pending: 0,
            until_event: 0,
        }
    }
}

impl Bus {
    pub fn step(&mut self, tcycles: u16) {
        self.pending += tcycles;

        if self.pending > self.until_event {
            self.catch_up();
        }
    }

    /// give all pending cycles to the peripherals at once
    pub fn catch_up(&mut self) {
        let tcycles = self.pending;
        self.pending = 0;

        // timer
        self.timer.step(tcycles);
        if let Some(irq) = self.timer.irq {
            self.raise_interrupt(irq);
            self.timer.irq = None;
        }

        // ppu
        self.ppu.step(tcycles);
        if let Some(irq) = self.ppu.irq.0 {
            self.raise_interrupt(irq);
            self.ppu.irq.0 = None;
        }
        if let Some(irq) = self.ppu.irq.1 {
            self.raise_interrupt(irq);
            self.ppu.irq.1 = None;
        }

        // apu
        self.apu.step(tcycles);

        // set until event
        self.until_event = self
            .ppu
            .cycles_until_event()
            .min(self.timer.cycles_until_event())
    }

    fn raise_interrupt(&mut self, irq: Interrupt) {
        // set if
        let if_bit = match irq {
            Interrupt::VBlank => 0,
            Interrupt::Stat => 1,
            Interrupt::Timer => 2,
            Interrupt::Serial => 3,
            Interrupt::Joypad => 4,
        };
        self.iflag |= 1 << if_bit;
    }

    // calculate mcycles until next event
    pub fn mcycles_until_event(&self) -> u8 {
        ((self.until_event - self.pending) / 4 + 1) as u8
    }

    // match peripheral ranges (need to catch up when cpu needs to access a peripheral)
    #[inline]
    pub fn needs_catch_up(&self, addr: u16) -> bool {
        matches!(addr, 0x8000..=0x9FFF | 0xFE00..=0xFE9F | 0xFF00..=0xFF7F)
    }
}

impl Mem for Bus {
    fn read(&self, addr: u16) -> u8 {
        match addr {
            // cartridge rom
            0x0000..=0x7FFF => self.cartridge.read(addr),
            // ppu vram
            0x8000..=0x9FFF => self.ppu.read(addr),
            // cartrdige exram
            0xA000..=0xBFFF => self.cartridge.read(addr),
            // work ram
            0xC000..=0xDFFF => self.wram[addr as usize - 0xC000],
            // echo ram
            0xE000..=0xFDFF => self.wram[addr as usize - 0xE000],
            // ppu oam
            0xFE00..=0xFE9F => self.ppu.read(addr),
            // interrupt flag register
            0xFF0F => self.iflag | 0xE0,
            // joypad
            0xFF00 => self.joypad.read(addr),
            // serial
            0xFF01 | 0xFF02 => self.serial.read(addr),
            // timer
            0xFF04..=0xFF07 => self.timer.read(addr),
            // ppu dma
            0xFF46 => 0xFF,
            // ppu internal registers
            0xFF40..=0xFF4B => self.ppu.read(addr),
            // apu
            0xFF10..=0xFF3F => self.apu.read(addr),
            // IO registers (temp)
            // 0xFF00..=0xFF7F => self.temp_io[addr as usize - 0xFF00],
            // hram
            0xFF80..=0xFFFE => self.hram[addr as usize - 0xFF80],
            // interrupt enable register
            0xFFFF => self.ie,
            // default 0xFF
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        // force a catch up on the next step
        if matches!(addr, 0xFF00..=0xFF7F) {
            self.until_event = 0;
        }
        match addr {
            // cartridge rom
            0x0000..=0x7FFF => self.cartridge.write(addr, val),
            // ppu vram
            0x8000..=0x9FFF => self.ppu.write(addr, val),
            // cartrdige exram
            0xA000..=0xBFFF => self.cartridge.write(addr, val),
            // work ram
            0xC000..=0xDFFF => self.wram[addr as usize - 0xC000] = val,
            // echo ram
            0xE000..=0xFDFF => self.wram[addr as usize - 0xE000] = val,
            // ppu oam
            0xFE00..=0xFE9F => self.ppu.write(addr, val),
            // interrupt flag register
            0xFF0F => self.iflag = val & 0x1F,
            // joypad
            0xFF00 => self.joypad.write(addr, val),
            // serial
            0xFF01 | 0xFF02 => self.serial.write(addr, val),
            // timer
            0xFF04..=0xFF07 => self.timer.write(addr, val),
            // ppu dma
            0xFF46 => {
                let src_addr = val as u16 * 0x100;
                for a in 0..0xA0 {
                    self.ppu.oam[a as usize] = self.read(src_addr + a);
                }
            }
            // ppu internal registers
            0xFF40..=0xFF4B => self.ppu.write(addr, val),
            // apu
            0xFF10..=0xFF3F => self.apu.write(addr, val),
            // IO registers (temp)
            // 0xFF00..=0xFF7F => self.temp_io[addr as usize - 0xFF00] = val,
            // hram
            0xFF80..=0xFFFE => self.hram[addr as usize - 0xFF80] = val,
            // interrupt enable register
            0xFFFF => self.ie = val,
            // default nothing
            _ => {}
        };
    }
}
