//! Personal builds have no updater command or service.
#[test]
fn centrally_managed_updates_api_is_absent() {
    let mut app = crate::control::new_app();
    assert!(!app.execute(&egui::Context::default(), "help.check_updates"));
}
