use std::fs::File;
use std::io::Read;

/// Estructura per emmagatzemar els resultats dels controls
pub struct EstatCheck {
    pub correcte: bool,
    pub detall: String,
}

/// Comprovació de la PoC: Llegir el Kernel actual des de /proc
pub fn comprovar_kernel() -> EstatCheck {
    match File::open("/proc/version") {
        Ok(mut fitxer) => {
            let mut contingut = String::new();
            if fitxer.read_to_string(&mut contingut).is_ok() {
                // Agafem només la primera línia curta per no omplir la pantalla
                let versió_curta = contingut.split_whitespace().nth(2).unwrap_or("Desconegut");
                EstatCheck {
                    correcte: true,
                    detall: format!("Linux Kernel: {}", versió_curta),
                }
            } else {
                EstatCheck {
                    correcte: false,
                    detall: "Error en llegir el contingut de /proc/version".to_string(),
                }
            }
        }
        Err(_) => EstatCheck {
            correcte: false,
            detall: "No es pot obrir /proc/version".to_string(),
        },
    }
}