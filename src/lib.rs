//! Notebook owns the cards. The host owns the window and isolation.
mod notebook;

/// Serve one independent notebook until the host closes its pipe.
pub fn run() -> std::io::Result<()> {
    let mut book = notebook::Notebook::default();
    yori_panel_api::serve(|event| book.update(event))
}
