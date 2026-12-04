//! Personal builds never contact a release source or offer an update popup.
use crate::control::{info, services_asking};
use craft::host::Host;
use craft::update::stack_dialogs::{UpdateCheckDialog, UpdatePromptDialog};
use egui_kittest::Harness;
use pdfcraft_ui_egui::PdfCraftApp;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[test]
fn centrally_managed_updates_never_contact_a_source_or_show_a_popup() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let source = Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(Some(craft::update::Release { tag: "v99.0.0".into(), version: craft::update::parse_version("v99.0.0"), ..Default::default() }))
        });
        let host = Arc::new(Host::builder(info()).build());
        let mut app = PdfCraftApp::with_host(host, services_asking(Some(source)));
        app.set_startup_update_check(true);
        app.check_for_updates();
        app
    });
    h.run_steps(8);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(!h.state().dialogs.is_open::<UpdateCheckDialog>());
    assert!(!h.state().dialogs.is_open::<UpdatePromptDialog>());
}
