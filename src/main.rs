mod app;

fn main() -> std::io::Result<()> {
    // unsafe {
    //     let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;        
    //     let mut entry = PROCESSENTRY32W {
    //         dwSize: size_of::<PROCESSENTRY32W>() as u32,
    //         ..Default::default()
    //     };
    //
    //     Process32FirstW(snapshot, &mut entry)?;
    //
    //     loop {
    //         let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
    //         let exe_name = String::from_utf16_lossy(&entry.szExeFile[..len]);
    //         println!("PID: {:<6} | Name: {}", entry.th32ProcessID, exe_name);
    //         if Process32NextW(snapshot, &mut entry).is_err() {
    //             break;
    //         }
    //     }
    //
    //     CloseHandle(snapshot)?;
    // }
    // Ok(())
    ratatui::run(|terminal| app::App::new().run(terminal))
}
