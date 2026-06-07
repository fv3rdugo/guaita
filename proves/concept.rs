// [Dependències a Cargo.toml: slint, slint-build]
slint::include_modules!();

fn main() {
    // 1. Instanciar la interfície gràfica de Slint
    let ui = AppWindow::new().unwrap();
    let ui_handle = ui.as_weak();

    // 2. Crear un fil en segon pla (Daemon de monitorització)
    std::thread::spawn(move || {
        loop {
            // Realitzar les comprovacions de seguretat en silenci
            let hi_ha_canvis = comprovar_fitxers_i_proc();

            if hi_ha_canvis {
                // Enviar l'alerta a la interfície gràfica de forma segura
                let ui_clone = ui_handle.clone();
                slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_clone.upgrade() {
                        // Això activa un avís o canvia un estat a la pantalla
                        ui.set_alerta_activa(true);
                        ui.set_missatge_error("Alerta: S'ha modificat un fitxer crític!".into());
                    }
                }).unwrap();
            }

            // Esperar X temps abans de la següent comprovació (ex: 5 segons)
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    });

    // 3. Executar la interfície gràfica (fil principal)
    ui.run().unwrap();
}

fn comprovar_fitxers_i_proc() -> bool {
    // Aquí aniria la teva lògica de lectura de fitxers.
    // Per exemple, comprovar si el hash d'un fitxer de configuració ha canviat
    // o si hi ha un procés nou no autoritzat a /proc.
    false
}