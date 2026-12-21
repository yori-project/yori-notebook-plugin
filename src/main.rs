fn main() -> std::process::ExitCode {
    match yori_notebook_plugin::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(_) => std::process::ExitCode::FAILURE,
    }
}
