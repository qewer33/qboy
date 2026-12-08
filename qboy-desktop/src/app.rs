use std::{fs, path::PathBuf};

use eframe::egui;
use qboy_core::{QBoy, cartridge::Cartridge, mem::Mem, qboy::QBoyResult};

use crate::{
    debug::{DebugLogLevel, DebugState, Trace},
    widgets::{Widget, lcd::Lcd},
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
    debug_mode: bool,
    boy: QBoy,
    lcd: Lcd,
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
            debug_mode: false,
            boy: QBoy::default(),
            lcd: Lcd::default(),
        }
    }
}

impl eframe::App for QBoyApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        let mut actions: Vec<Option<QBoyAppAction>> = vec![];

        // update LCD texture if boy frame ready
        if self.boy.bus.ppu.frame_ready {
            self.lcd.update_texture(&ui, self.boy.bus.ppu.framebuf);
            self.boy.bus.ppu.frame_ready = false;
        }

        // top toolbar
        egui::Panel::top("top_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.debug.running, egui::Button::new("▶ Run"))
                    .clicked()
                {
                    actions.push(Some(QBoyAppAction::RunBoy));
                }
                if ui
                    .add_enabled(self.debug.running, egui::Button::new("⏹ Stop"))
                    .clicked()
                {
                    actions.push(Some(QBoyAppAction::StopBoy));
                }
                if ui
                    .add_enabled(!self.debug.running, egui::Button::new("🔄 Reset"))
                    .clicked()
                {
                    actions.push(Some(QBoyAppAction::ResetBoy));
                }
                ui.separator();
                if ui
                    .add_enabled(!self.debug.running, egui::Button::new("➜] Load ROM"))
                    .clicked()
                {
                    let path = rfd::FileDialog::new().pick_file();
                    if let Some(path) = path {
                        actions.push(Some(QBoyAppAction::LoadCartridge(path)));
                    }
                }
                ui.separator();
                ui.checkbox(&mut self.debug_mode, "Debug mode");
            });
        });

        // central panel
        egui::CentralPanel::default().show(ui, |ui| {
            self.lcd.show(ui, &self.boy);
        });

        // display debug windows
        if self.debug_mode {
            for window in self.windows.iter_mut() {
                actions.push(window.show(ui, &mut self.boy, &mut self.debug));
            }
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
                        self.boy.reset();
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
                self.boy.bus.read(self.boy.cpu.regs.pc.wrapping_add(1)),
                self.boy.bus.read(self.boy.cpu.regs.pc.wrapping_add(2)),
                self.boy.bus.read(self.boy.cpu.regs.pc.wrapping_add(3)),
                self.boy.bus.read(self.boy.cpu.regs.pc.wrapping_add(4)),
            ],
            regs: self.boy.cpu.regs.clone(),
        }
    }
}
