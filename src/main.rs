slint::include_modules!();

mod checks;

fn main() -> Result<(), slint::PlatformError> {
    // Inicialitzar el sistema de traduccions de Slint de GNU Gettext
    // Busca els fitxers .mo a la carpeta indicada
    slint::init_translations!(concat!(env!("CARGO_MANIFEST_DIR"), "/i18n"));

    let ui = AppWindow::new()?;
    let ui_handle = ui.as_weak();

    // FIL 1: Execució del Daemon en segon pla per al check automàtic
    std::thread::spawn(move || {
        loop {
            // Executem el nostre check de la PoC
            let resultat = checks::comprovar_kernel();

            // Enviem el resultat a la interfície gràfica de forma segura
            let ui_clone = ui_handle.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_clone.upgrade() {
                    ui.set_estatus_ok(resultat.correcte);
                    ui.set_estatus_text(resultat.detall.into());
                }
            });

            // Temps d'espera del daemon (ex: 5 segons)
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    });

    // FIL 2: Acció manual quan l'usuari clica el botó
    let ui_handle_manual = ui.as_weak();
    ui.on_demanar_comprovacio_manual(move || {
        if let Some(ui) = ui_handle_manual.upgrade() {
            let resultat = checks::comprovar_kernel();
            ui.set_estatus_ok(resultat.correcte);
            ui.set_estatus_text(format!("(Manual) {}", resultat.detall).into());
        }
    });

    ui.run()
}