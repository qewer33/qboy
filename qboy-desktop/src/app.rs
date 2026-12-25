use std::{fs, path::PathBuf};

use eframe::egui;
use gilrs::Gilrs;
use qboy_core::{QBoy, cartridge::Cartridge, mem::Mem, qboy::QBoyResult};

use crate::{
    audio::Audio,
    config::QBoyAppConfig,
    debug::{DebugLogLevel, DebugState, Trace},
    widgets::{Widget, bottombar::Bottombar, lcd::Lcd, toolbar::Toolbar},
    windows::{
        Window, cartridge::CartridgeWindow, cpu::CpuWindow, logs::LogsWindow,
        memview::MemViewWindow, ppu::PpuWindow, serial::SerialWindow, testroms::TestRomsWindow,
        trace::TraceWindow,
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
    config: QBoyAppConfig,
    windows: Vec<Box<dyn Window>>,
    debug: DebugState,
    boy: QBoy,
    lcd: Lcd,
    toolbar: Toolbar,
    bottombar: Bottombar,
    audio: Audio,
    gilrs: Gilrs,
}

impl Default for QBoyApp {
    fn default() -> Self {
        Self {
            config: QBoyAppConfig::default(),
            windows: vec![
                Box::new(CpuWindow::default()),
                Box::new(TestRomsWindow::default()),
                Box::new(CartridgeWindow::default()),
                Box::new(SerialWindow::default()),
                Box::new(LogsWindow::default()),
                Box::new(TraceWindow::default()),
                Box::new(MemViewWindow::default()),
                Box::new(PpuWindow::default()),
            ],
            debug: DebugState::default(),
            boy: QBoy::default(),
            lcd: Lcd::default(),
            toolbar: Toolbar::default(),
            bottombar: Bottombar::default(),
            gilrs: Gilrs::new().unwrap(),
            audio: Audio::default(),
        }
    }
}

impl eframe::App for QBoyApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.config);
    }

    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        let actions = self.display_ui(ui);

        self.apply_actions(actions);

        self.run_boy();

        if self.debug.running {
            self.handle_input(ui);
            self.update_lcd(ui);

            let samples = std::mem::take(&mut self.boy.bus.apu.samples);
            self.audio.push(self.boy.audio_samples());

            ui.request_repaint(); // continous mode
        }
    }
}

impl QBoyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = cc
            .storage
            .and_then(|s| eframe::get_value(s, eframe::APP_KEY))
            .unwrap_or_default();

        Self {
            config,
            ..Default::default()
        }
    }

    fn display_ui(&mut self, ui: &mut egui::Ui) -> Vec<Option<QBoyAppAction>> {
        let mut actions: Vec<Option<QBoyAppAction>> = vec![];

        // top toolbar
        egui::Panel::top("top_toolbar").show(ui, |ui| {
            actions.push(
                self.toolbar
                    .show(ui, &self.boy, &self.debug, &mut self.config),
            );
        });

        // bottom toolbar
        egui::Panel::bottom("bottom_toolbar").show(ui, |ui| {
            actions.push(
                self.bottombar
                    .show(ui, &self.boy, &self.debug, &mut self.config),
            );
        });

        // central panel
        egui::CentralPanel::default().show(ui, |ui| {
            self.lcd.show(ui, &self.boy, &self.debug, &mut self.config);
        });

        // display debug windows
        if self.toolbar.debug_mode {
            for window in self.windows.iter_mut() {
                actions.push(window.show(ui, &mut self.boy, &mut self.debug));
            }
        }

        actions
    }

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
        while mcycles < 17_556 {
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

    fn update_lcd(&mut self, ui: &egui::Ui) {
        if self.boy.bus.ppu.frame_ready {
            self.lcd.update_texture(
                &ui,
                self.boy.bus.ppu.framebuf,
                self.config.view.shade_themes[self.config.view.selected_theme].1,
            );
            self.boy.bus.ppu.frame_ready = false;
        }
    }

    fn handle_input(&mut self, ui: &mut egui::Ui) {
        // read and apply keyboard inputs
        ui.input(|i| {
            for (key, button) in &self.config.input.keyboard_map {
                if i.key_pressed(*key) {
                    self.boy.press_joypad_button(*button);
                }
                if i.key_released(*key) {
                    self.boy.release_joypad_button(*button);
                }
            }
        });

        // read and apply gamepad input
        while let Some(gilrs::Event { event, .. }) = self.gilrs.next_event() {
            for (key, button) in &self.config.input.gamepad_map {
                match event {
                    gilrs::EventType::ButtonPressed(event_key, _) => {
                        if *key == event_key {
                            self.boy.press_joypad_button(*button);
                        }
                    }
                    gilrs::EventType::ButtonReleased(event_key, _) => {
                        if *key == event_key {
                            self.boy.release_joypad_button(*button);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
