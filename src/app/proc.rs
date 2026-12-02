use ratatui::widgets::Row;


#[derive(Debug)]
pub struct Process {
    pid: u32,
    ppid: u32,
    name: String
}

impl Process {
   pub fn new(pid: u32, ppid: u32, name: &str) -> Self {
        Self {
            pid: pid,
            ppid: ppid,
            name: String::from(name)
        }
   } 
}

impl<'a> From<Process> for Row<'a> {
    fn from(proc: Process) -> Self {
        Self::new([
            proc.pid.to_string(),
            proc.ppid.to_string(),
            proc.name
        ])
    }
} 

impl<'a> From<&Process> for Row<'a> {
    fn from(proc: &Process) -> Self { 
        Self::new([
           proc.pid.to_string(),
           proc.ppid.to_string(),
           proc.name.clone()
        ])
    }
}

pub fn query_procs() -> Vec<Process> {
    vec![
        Process::new(0, 0, "systemd"),
        Process::new(1, 0, "bash"),
        Process::new(2, 1, "ls")
    ]
}


fn query_procs_windows() -> Vec<Process> {
    todo!()
}


fn query_procs_linux() -> Vec<Process> {
    todo!()
}

fn query_procs_macOS() -> Vec<Process> {
    todo!()
}
