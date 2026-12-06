use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
};

use eframe::egui;
use qboy_core::{
    QBoy, cartridge::Cartridge, cpu::registers::Registers, mem::Mem, qboy::QBoyResult,
};

use crate::{
    debug::{DebugLogLevel, DebugState, Trace},
    windows::{
        Window, cartridge::CartridgeWindow, cpu::CpuWindow, logs::LogsWindow,
        memview::MemViewWindow, serial::SerialWindow, testroms::TestRomsWindow, trace::TraceWindow,
    },
};

pub enum QBoyAppAction {
    RunBoy,
    StopBoy,
    StepBoy,
    ResetBoy,
    LoadTestROM(String),
    LoadCartridge(PathBuf),
    UnloadCartridge,
    ClearTrace,
    ToggleLogStdout,
}

pub struct QBoyApp {
    windows: Vec<Box<dyn Window>>,
    debug: DebugState,
    boy: QBoy,
}

impl Default for QBoyApp {
    fn default() -> Self {
        Self {
            windows: vec![
                Box::new(CpuWindow::default()),
                Box::new(TestRomsWindow::default()),
                Box::new(CartridgeWindow::default()),
                Box::new(SerialWindow::default()),
                Box::new(LogsWindow::default()),
                Box::new(TraceWindow::default()),
                Box::new(MemViewWindow::default()),
            ],
            debug: DebugState::default(),
            boy: QBoy::default(),
        }
    }
}

impl eframe::App for QBoyApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        let mut actions: Vec<Option<QBoyAppAction>> = vec![];

        // central panel
        egui::CentralPanel::default().show_inside(ui, |ui| {});

        // display windows
        for window in self.windows.iter_mut() {
            actions.push(window.show(ui, &mut self.boy, &mut self.debug));
        }

        self.apply_actions(actions);

        self.run_boy();

        // continous mode if running
        if self.debug.running {
            ui.request_repaint();
        }
    }
}

impl QBoyApp {
    fn apply_actions(&mut self, actions: Vec<Option<QBoyAppAction>>) {
        for action in actions {
            if let Some(action) = action {
                match action {
                    QBoyAppAction::RunBoy => {
                        self.debug.running = true;
                    }
                    QBoyAppAction::StopBoy => {
                        self.debug.running = false;
                    }
                    QBoyAppAction::StepBoy => match self.step_boy() {
                        Ok(_) => {}
                        Err(err) => {
                            self.debug
                                .log(DebugLogLevel::Error, format!("QBoy: {}", err));
                        }
                    },
                    QBoyAppAction::ResetBoy => {
                        self.boy.cpu.reset();
                    }
                    QBoyAppAction::LoadTestROM(test_rom) => {
                        let rom_path = format!("./roms/tests/{test_rom}");
                        let rom = fs::read(rom_path).unwrap();

                        match Cartridge::from_bytes(rom) {
                            Ok(cartridge) => self.boy.bus.cartridge = cartridge,
                            Err(err) => self
                                .debug
                                .log(DebugLogLevel::Error, format!("QBoy: {}", err)),
                        }
                        self.boy.serial_flush();
                    }
                    QBoyAppAction::LoadCartridge(path) => {
                        let rom = fs::read(path).unwrap();

                        match Cartridge::from_bytes(rom) {
                            Ok(cartridge) => self.boy.bus.cartridge = cartridge,
                            Err(err) => self
                                .debug
                                .log(DebugLogLevel::Error, format!("QBoy: {}", err)),
                        }
                        self.boy.serial_flush();
                    }
                    QBoyAppAction::UnloadCartridge => {
                        self.boy.bus.cartridge = Cartridge::empty();
                        self.boy.serial_flush();
                    }
                    QBoyAppAction::ClearTrace => {
                        self.debug.trace_buff.clear();
                    }
                    QBoyAppAction::ToggleLogStdout => {
                        self.debug.log_stdout = !self.debug.log_stdout;
                    }
                }
            }
        }
    }

    fn run_boy(&mut self) {
        if !self.debug.running {
            return;
        }

        let mut mcycles: u32 = 0;
        // holy magic number (rough m-cycles per frame)
        while mcycles < 17556 {
            match self.step_boy() {
                Ok(cycles) => {
                    mcycles += cycles as u32;
                }
                Err(err) => {
                    self.debug.running = false;
                    self.debug
                        .log(DebugLogLevel::Error, format!("QBoy: {}", err));
                    break;
                }
            }
        }
    }

    fn step_boy(&mut self) -> QBoyResult<u8> {
        let trace = self.step_trace();
        self.debug.trace(trace);

        if self.debug.log_stdout {
            println!("{}", self.boy.cpu.regs.log_state(&self.boy.bus));
        }

        self.boy.step_cpu()
    }

    fn step_trace(&mut self) -> Trace {
        Trace {
            opcode: self.boy.bus.read(self.boy.cpu.regs.pc),
            post_opcode: [
                self.boy.bus.read(self.boy.cpu.regs.pc + 1),
                self.boy.bus.read(self.boy.cpu.regs.pc + 2),
                self.boy.bus.read(self.boy.cpu.regs.pc + 3),
                self.boy.bus.read(self.boy.cpu.regs.pc + 4),
            ],
            regs: self.boy.cpu.regs.clone(),
        }
    }
}
