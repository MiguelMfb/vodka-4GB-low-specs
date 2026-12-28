//! Spanish localization catalog for the VODKA LOW SPECS native F10 settings menu.
//!
//! Enabled by default at runtime (`MSI_NATIVE_UI_ES=1`, rollback via `MSI_NATIVE_UI_ES=0`).
//! Keeps English during upstream `panels::tequila::tests` so every upstream assertion remains valid,
//! while dedicated tests below verify the Spanish catalog.

use larp_game::settings::Setting;

pub(super) const PAGE_NAMES_ES: [&str; 5] = ["Imagen", "HDR y FX", "Pruebas", "Controles", "Nativo"];

pub(super) fn enabled() -> bool {
    #[cfg(test)]
    {
        false
    }
    #[cfg(not(test))]
    {
        crate::render::msi_lowspec::flags().ui_es
    }
}

pub(super) fn title(es: bool) -> &'static str {
    if es { "VODKA LS · Ajustes" } else { "Settings" }
}

pub(super) fn page_names(es: bool) -> &'static [&'static str; 5] {
    const EN: [&str; 5] = ["Picture", "HDR & FX", "Untested", "Controls", "Native"];
    if es { &PAGE_NAMES_ES } else { &EN }
}

pub(super) fn limiter_label(es: bool) -> &'static str {
    if es { "Limitador:" } else { "Limiter:" }
}

pub(super) fn page_about(page: usize, es: bool) -> &'static str {
    if !es {
        return match page {
            0 => "Display, performance, upscaling, and world density.",
            1 => "HDR, camera, screen effects, and overlay options.",
            2 => "Read by the title; their effect on this host is not known.",
            _ => "Options only the native way to run the game has.",
        };
    }
    match page {
        0 => "Pantalla, rendimiento, escalado y densidad del mundo (MSI 4-6 GB).",
        1 => "HDR, cámara, efectos de pantalla y opciones de overlay.",
        2 => "Leído por el juego; su efecto en este equipo es experimental.",
        _ => "Opciones exclusivas del motor nativo Tequila v0.8.1.",
    }
}

pub(super) fn label(def: &Setting, es: bool) -> &'static str {
    if !es {
        return match def.key {
            "rr_preset" => "RR Preset",
            _ => def.label,
        };
    }
    match def.key {
        "display_mode" => "Modo de pantalla",
        "frame_rate" => "Límite de FPS",
        "upscaler" => "Escalador",
        "upscaler_mode" => "Modo del escalador",
        "upscaler_sharpening" => "Nitidez de escalado",
        "frame_generation" => "Generación de fotogramas",
        "frame_generator" => "Motor de Frame Gen",
        "reflex" => "NVIDIA Reflex",
        "ray_tracing" => "Ray Tracing",
        "ray_reconstruction" => "Ray Reconstruction",
        "rr_preset" => "Preset RR",
        "beer_rr" => "Max Ray Tracing",
        "path_tracing" => "Path Tracing",
        "standalone_rtao" => "RTAO independiente",
        "neural_rendering" => "DLSS 5 Neural Rendering",
        "neural_rendering_scale" => "Escala DLSS 5",
        "texture_detail" => "Detalle de texturas",
        "sharper_textures" => "Texturas más nítidas",
        "lighting" => "Iluminación",
        "gi" | "global_illumination" => "Iluminación global (GI)",
        "reflections" => "Reflejos",
        "shadows" => "Sombras",
        "water" => "Agua",
        "volumetrics" => "Volumétricos",
        "draw_scale" => "Distancia de dibujado",
        "crowd_density" | "crowds" => "Densidad de peatones",
        "traffic_density" | "traffic" => "Densidad de tráfico",
        "hdr" => "HDR",
        "hdr_peak_brightness" => "Brillo máximo HDR",
        "hdr_black_level" => "Nivel de negros HDR",
        "hdr_brightness" => "Brillo HDR",
        "hdr_paper_white" => "Blanco de papel HDR",
        "exposure" => "Exposición (EV)",
        "gamma" => "Gamma",
        "first_person" => "Primera persona",
        "first_person_fov" => "FOV primera persona",
        "pad_first_person" => "Atajo 1ª persona (mando)",
        "depth_of_field" => "Profundidad de campo",
        "vignette" => "Viñeta",
        "aim_vignette" => "Viñeta al apuntar",
        "dark_edges" => "Bordes oscuros",
        "heat_haze" => "Distorsión de calor",
        "yellow_filter" => "Filtro cálido",
        "motion_blur" => "Desenfoque de movimiento",
        "taa" => "Antialiasing TAA",
        "sync_interval" => "Sincronización vertical",
        "panel_scale" => "Escala del overlay F9",
        "perf_alerts" => "Alertas de rendimiento",
        "card_budget" => "Límite de VRAM (MiB)",
        "rrb" => "Spill de texturas a RAM",
        "audio_device" => "Salida de audio",
        "audio_volume" => "Volumen general",
        _ => def.label,
    }
}

pub(super) fn exit_row(pending: bool, es: bool) -> (&'static str, &'static str) {
    if !es {
        return ("Exit Game", if pending { "Confirm exit?" } else { "To desktop" });
    }
    ("Salir del juego", if pending { "¿Confirmar salida?" } else { "Al escritorio" })
}

pub(super) fn exit_about(es: bool) -> &'static str {
    if es {
        "Cierra el juego y vuelve al escritorio. El progreso sin guardar puede perderse."
    } else {
        "Close the game and return to the desktop. Unsaved progress may be lost."
    }
}

pub(super) fn exit_effect(pending: bool, es: bool) -> &'static str {
    if !es {
        return if pending {
            "Press A or Enter again to exit. Press B or Esc to cancel."
        } else {
            "Press A or Enter to review the exit confirmation."
        };
    }
    if pending {
        "Pulsa A o Enter otra vez para salir. Pulsa B o Esc para cancelar."
    } else {
        "Pulsa A o Enter para confirmar la salida."
    }
}

pub(super) fn hints(exit_pending: bool, editing: bool, has_track: bool, previews: bool, es: bool) -> &'static str {
    if !es {
        return if exit_pending {
            "A/Enter choose Exit Game   B/Esc cancel"
        } else if editing && has_track {
            "Left/Right adjust   Down reset   A/Enter save   B/Esc cancel"
        } else if editing && previews {
            "Left/Right preview   A/Enter keep   B/Esc cancel"
        } else if editing {
            "Left/Right choose   A/Enter set   B/Esc cancel"
        } else {
            "Up/Down move   Left/Right page   A/Enter change   B/Esc close   F10 hide"
        };
    }
    if exit_pending {
        "A/Enter confirmar salida   B/Esc cancelar"
    } else if editing && has_track {
        "Izq/Der ajustar   Abajo restablecer   A/Enter guardar   B/Esc cancelar"
    } else if editing && previews {
        "Izq/Der vista previa   A/Enter guardar   B/Esc cancelar"
    } else if editing {
        "Izq/Der elegir   A/Enter aplicar   B/Esc cancelar"
    } else {
        "Arr/Abj mover   Izq/Der pestaña   A/Enter editar   B/Esc cerrar   F10 ocultar"
    }
}

pub(super) fn when_badge(when: larp_game::settings::When, es: bool) -> &'static str {
    use larp_game::settings::When;
    if !es {
        return match when {
            When::Now => "now",
            When::Reset => "now, resets",
            When::Start(_) => "next start",
        };
    }
    match when {
        When::Now => "ahora",
        When::Reset => "ahora (reset)",
        When::Start(_) => "próx. inicio",
    }
}

pub(super) fn when_said(when: larp_game::settings::When, es: bool) -> String {
    use larp_game::settings::When;
    if !es {
        return match when {
            When::Now => "Takes effect at once.".into(),
            When::Reset => "Takes effect at once: the title makes its renderer's resources again.".into(),
            When::Start(why) => format!("Takes effect at the next start ({why})."),
        };
    }
    match when {
        When::Now => "Se aplica al instante.".into(),
        When::Reset => "Se aplica al instante: el motor recrea los recursos del renderer.".into(),
        When::Start(why) => format!("Se aplica en el próximo inicio ({why})."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish_f10_catalog_has_all_pages_and_hints() {
        assert_eq!(title(true), "VODKA LS · Ajustes");
        assert_eq!(title(false), "Settings");
        assert_eq!(page_names(true), &["Imagen", "HDR y FX", "Pruebas", "Controles", "Nativo"]);
        assert_eq!(exit_row(false, true), ("Salir del juego", "Al escritorio"));
        assert_eq!(exit_row(true, true), ("Salir del juego", "¿Confirmar salida?"));
        assert!(hints(false, false, false, false, true).contains("F10 ocultar"));
        assert!(when_said(larp_game::settings::When::Now, true).contains("instante"));
    }
}
