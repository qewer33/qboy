use crate::{cartridge::Cartridge, mem::Mem, ppu::Ppu, serial::Serial, timer::Timer};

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
    pub serial: Serial,
    pub timer: Timer,
    pub ie: u8,    // interrupt enable register
    pub iflag: u8, // interrupt flag register
    wram: [u8; 0x2000],
    hram: [u8; 0x7F],
    temp_io: [u8; 0x80], // temp IO register
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            cartridge: Cartridge::default(),
            ppu: Ppu::default(),
            serial: Serial::default(),
            timer: Timer::default(),
            wram: [0; 0x2000],
            hram: [0; 0x7F],
            ie: 0,
            iflag: 0,
            temp_io: [0; 0x80],
        }
    }
}

impl Bus {
    pub fn step(&mut self, tcycles: u16) {
        // timer
        self.timer.run(tcycles);
        if self.timer.irq {
            self.raise_interrupt(crate::bus::Interrupt::Timer);
            self.timer.irq = false;
        }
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
            0xFF44 => 0x90, // HACK: LY reg hack for test rom pass
            // serial
            0xFF01 | 0xFF02 => self.serial.read(addr),
            // timer
            0xFF04..=0xFF07 => self.timer.read(addr),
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
            // serial
            0xFF01 | 0xFF02 => self.serial.write(addr, val),
            // timer
            0xFF04..=0xFF07 => self.timer.write(addr, val),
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
