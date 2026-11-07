use crate::windows::{cpu::CpuWindow, testroms::TestRomsWindow};

mod cpu;
mod memview;
mod serial;
mod testroms;

#[derive(Default)]
pub struct Windows {
    pub cpu_window: CpuWindow,
    pub test_roms_window: TestRomsWindow,
}
