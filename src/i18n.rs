//! Minimal UI localization (English fallback + Spanish).

use crate::wallpaper::sources::Section;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

impl Lang {
    pub fn from_code(code: &str) -> Lang {
        let lower = code.trim().to_ascii_lowercase();
        if lower.starts_with("es") {
            Lang::Es
        } else {
            Lang::En
        }
    }

    pub fn section(self, s: Section) -> &'static str {
        match (self, s) {
            (Lang::Es, Section::Calm) => "Calma",
            (Lang::Es, Section::Anime) => "Anime",
            (Lang::Es, Section::Ghibli) => "Ghibli",
            (Lang::Es, Section::Nature) => "Naturaleza",
            (Lang::Es, Section::Space) => "Espacio",
            (Lang::Es, Section::City) => "Ciudad",
            (Lang::Es, Section::Minimal) => "Minimal",
            (Lang::Es, Section::Today) => "Hoy",
            (Lang::Es, Section::Photos) => "Fotos",
            (Lang::En, Section::Calm) => "Calm",
            (Lang::En, Section::Anime) => "Anime",
            (Lang::En, Section::Ghibli) => "Ghibli",
            (Lang::En, Section::Nature) => "Nature",
            (Lang::En, Section::Space) => "Space",
            (Lang::En, Section::City) => "City",
            (Lang::En, Section::Minimal) => "Minimal",
            (Lang::En, Section::Today) => "Today",
            (Lang::En, Section::Photos) => "Photos",
        }
    }

    pub fn yours(self) -> &'static str {
        match self {
            Lang::Es => "Tu fondo",
            Lang::En => "Your wallpaper",
        }
    }

    pub fn daily(self) -> &'static str {
        match self {
            Lang::Es => "Diario",
            Lang::En => "Daily",
        }
    }

    pub fn daily_tip(self) -> &'static str {
        match self {
            Lang::Es => "Cambiar cada día",
            Lang::En => "Auto-change daily",
        }
    }

    pub fn refresh(self) -> &'static str {
        match self {
            Lang::Es => "Actualizar",
            Lang::En => "Refresh",
        }
    }

    pub fn open_folder(self) -> &'static str {
        match self {
            Lang::Es => "Carpeta",
            Lang::En => "Folder",
        }
    }

    pub fn loading(self) -> &'static str {
        match self {
            Lang::Es => "Cargando fondos…",
            Lang::En => "Loading wallpapers…",
        }
    }

    pub fn applying(self) -> &'static str {
        match self {
            Lang::Es => "Aplicando fondo…",
            Lang::En => "Applying wallpaper…",
        }
    }

    pub fn applied(self) -> &'static str {
        match self {
            Lang::Es => "Fondo aplicado",
            Lang::En => "Wallpaper applied",
        }
    }

    pub fn restored(self) -> &'static str {
        match self {
            Lang::Es => "Tu fondo original está de vuelta",
            Lang::En => "Original wallpaper restored",
        }
    }

    pub fn current(self) -> &'static str {
        match self {
            Lang::Es => "Activo",
            Lang::En => "Active",
        }
    }

    pub fn click_to_apply(self) -> &'static str {
        match self {
            Lang::Es => "Clic para aplicar",
            Lang::En => "Click to apply",
        }
    }

    pub fn no_pictures(self) -> &'static str {
        match self {
            Lang::Es => "No hay fondos cargados todavía.",
            Lang::En => "No wallpapers loaded yet.",
        }
    }

    pub fn retry(self) -> &'static str {
        match self {
            Lang::Es => "Reintentar",
            Lang::En => "Retry",
        }
    }

    pub fn err_offline(self) -> &'static str {
        match self {
            Lang::Es => "El servicio de imágenes no respondió",
            Lang::En => "The picture service didn't answer",
        }
    }

    pub fn err_not_set(self) -> &'static str {
        match self {
            Lang::Es => "Windows no tomó la imagen",
            Lang::En => "Windows didn't take the picture",
        }
    }

    pub fn err_not_kept(self) -> &'static str {
        match self {
            Lang::Es => "No se pudo guardar copia de tu fondo, no se cambió nada",
            Lang::En => "Couldn't keep a copy of your own wallpaper, so nothing was changed",
        }
    }

    pub fn err_no_yours(self) -> &'static str {
        match self {
            Lang::Es => "No hay un fondo tuyo guardado para volver",
            Lang::En => "There is no wallpaper of your own to go back to",
        }
    }

    pub fn err_save(self) -> &'static str {
        match self {
            Lang::Es => "No se pudo guardar la imagen",
            Lang::En => "Couldn't save the picture",
        }
    }

    pub fn source_bing(self) -> &'static str {
        "Bing"
    }

    pub fn source_wallhaven(self) -> &'static str {
        "Wallhaven"
    }

    pub fn source_picsum(self) -> &'static str {
        "Unsplash / Picsum"
    }

    pub fn translate_error(self, key: &str) -> String {
        match key {
            "offline" => self.err_offline().to_string(),
            "not_set" => self.err_not_set().to_string(),
            "not_kept" => self.err_not_kept().to_string(),
            "no_yours" => self.err_no_yours().to_string(),
            "save" => self.err_save().to_string(),
            other => other.to_string(),
        }
    }
}
