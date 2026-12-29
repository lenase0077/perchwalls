//! UI localization (13 languages, English fallback).
//! Section names and error messages are adapted from PixelPerch's translation packs (MIT, Rover1218).

use crate::wallpaper::sources::Section;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    PtBr,
    De,
    Fr,
    Tr,
    Ru,
    Ja,
    Ko,
    Vi,
    Hi,
    ZhHans,
    ZhHant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Applying,
    Applied,
    Restored,
}

impl Status {
    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Applying => lang.applying(),
            Self::Applied => lang.applied(),
            Self::Restored => lang.restored(),
        }
    }
}

impl Lang {
    /// Parses a BCP-47 language tag (e.g. `es-419`, `zh-Hant`, `zh-TW`, `pt-BR`, `tr`).
    /// Falls back to English for unknown codes.
    pub fn from_code(code: &str) -> Lang {
        let lower = code.trim().to_ascii_lowercase();
        let primary = lower.split(['-', '_']).next().unwrap_or("");
        match primary {
            "es" => Lang::Es,
            "pt" => Lang::PtBr,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "tr" => Lang::Tr,
            "ru" => Lang::Ru,
            "ja" => Lang::Ja,
            "ko" => Lang::Ko,
            "vi" => Lang::Vi,
            "hi" => Lang::Hi,
            "zh" => {
                let hant = ["-tw", "-hk", "-mo", "-hant", "_tw", "_hk", "_mo", "_hant"]
                    .iter()
                    .any(|s| lower.contains(s));
                if hant { Lang::ZhHant } else { Lang::ZhHans }
            }
            _ => Lang::En,
        }
    }

    pub fn section(self, s: Section) -> &'static str {
        match (self, s) {
            (Lang::En, Section::Calm) => "Calm",
            (Lang::En, Section::Anime) => "Anime",
            (Lang::En, Section::Ghibli) => "Ghibli",
            (Lang::En, Section::Nature) => "Nature",
            (Lang::En, Section::Space) => "Space",
            (Lang::En, Section::City) => "City",
            (Lang::En, Section::Minimal) => "Minimal",
            (Lang::En, Section::Today) => "Today",
            (Lang::En, Section::Photos) => "Photos",

            (Lang::Es, Section::Calm) => "Calma",
            (Lang::Es, Section::Anime) => "Anime",
            (Lang::Es, Section::Ghibli) => "Ghibli",
            (Lang::Es, Section::Nature) => "Naturaleza",
            (Lang::Es, Section::Space) => "Espacio",
            (Lang::Es, Section::City) => "Ciudad",
            (Lang::Es, Section::Minimal) => "Minimalista",
            (Lang::Es, Section::Today) => "Hoy",
            (Lang::Es, Section::Photos) => "Fotos",

            (Lang::PtBr, Section::Calm) => "Calma",
            (Lang::PtBr, Section::Anime) => "Anime",
            (Lang::PtBr, Section::Ghibli) => "Ghibli",
            (Lang::PtBr, Section::Nature) => "Natureza",
            (Lang::PtBr, Section::Space) => "Espaço",
            (Lang::PtBr, Section::City) => "Cidade",
            (Lang::PtBr, Section::Minimal) => "Minimalista",
            (Lang::PtBr, Section::Today) => "Hoje",
            (Lang::PtBr, Section::Photos) => "Fotos",

            (Lang::De, Section::Calm) => "Ruhig",
            (Lang::De, Section::Anime) => "Anime",
            (Lang::De, Section::Ghibli) => "Ghibli",
            (Lang::De, Section::Nature) => "Natur",
            (Lang::De, Section::Space) => "Weltraum",
            (Lang::De, Section::City) => "Stadt",
            (Lang::De, Section::Minimal) => "Minimal",
            (Lang::De, Section::Today) => "Heute",
            (Lang::De, Section::Photos) => "Fotos",

            (Lang::Fr, Section::Calm) => "Calme",
            (Lang::Fr, Section::Anime) => "Anime",
            (Lang::Fr, Section::Ghibli) => "Ghibli",
            (Lang::Fr, Section::Nature) => "Nature",
            (Lang::Fr, Section::Space) => "Espace",
            (Lang::Fr, Section::City) => "Ville",
            (Lang::Fr, Section::Minimal) => "Minimaliste",
            (Lang::Fr, Section::Today) => "Aujourd'hui",
            (Lang::Fr, Section::Photos) => "Photos",

            (Lang::Tr, Section::Calm) => "Sakin",
            (Lang::Tr, Section::Anime) => "Anime",
            (Lang::Tr, Section::Ghibli) => "Ghibli",
            (Lang::Tr, Section::Nature) => "Doğa",
            (Lang::Tr, Section::Space) => "Uzay",
            (Lang::Tr, Section::City) => "Şehir",
            (Lang::Tr, Section::Minimal) => "Minimal",
            (Lang::Tr, Section::Today) => "Bugün",
            (Lang::Tr, Section::Photos) => "Fotoğraflar",

            (Lang::Ru, Section::Calm) => "Спокойная",
            (Lang::Ru, Section::Anime) => "Аниме",
            (Lang::Ru, Section::Ghibli) => "Ghibli",
            (Lang::Ru, Section::Nature) => "Природа",
            (Lang::Ru, Section::Space) => "Космос",
            (Lang::Ru, Section::City) => "Город",
            (Lang::Ru, Section::Minimal) => "Минимализм",
            (Lang::Ru, Section::Today) => "Сегодня",
            (Lang::Ru, Section::Photos) => "Фотографии",

            (Lang::Ja, Section::Calm) => "ゆったり",
            (Lang::Ja, Section::Anime) => "アニメ",
            (Lang::Ja, Section::Ghibli) => "ジブリ",
            (Lang::Ja, Section::Nature) => "自然",
            (Lang::Ja, Section::Space) => "宇宙",
            (Lang::Ja, Section::City) => "都市",
            (Lang::Ja, Section::Minimal) => "ミニマル",
            (Lang::Ja, Section::Today) => "今日",
            (Lang::Ja, Section::Photos) => "写真",

            (Lang::Ko, Section::Calm) => "차분함",
            (Lang::Ko, Section::Anime) => "애니",
            (Lang::Ko, Section::Ghibli) => "Ghibli",
            (Lang::Ko, Section::Nature) => "자연",
            (Lang::Ko, Section::Space) => "우주",
            (Lang::Ko, Section::City) => "도시",
            (Lang::Ko, Section::Minimal) => "미니멀",
            (Lang::Ko, Section::Today) => "오늘",
            (Lang::Ko, Section::Photos) => "사진",

            (Lang::Vi, Section::Calm) => "Êm dịu",
            (Lang::Vi, Section::Anime) => "Anime",
            (Lang::Vi, Section::Ghibli) => "Ghibli",
            (Lang::Vi, Section::Nature) => "Thiên nhiên",
            (Lang::Vi, Section::Space) => "Vũ trụ",
            (Lang::Vi, Section::City) => "Thành phố",
            (Lang::Vi, Section::Minimal) => "Tối giản",
            (Lang::Vi, Section::Today) => "Hôm nay",
            (Lang::Vi, Section::Photos) => "Ảnh",

            (Lang::Hi, Section::Calm) => "शांत",
            (Lang::Hi, Section::Anime) => "एनीमे",
            (Lang::Hi, Section::Ghibli) => "Ghibli",
            (Lang::Hi, Section::Nature) => "प्रकृति",
            (Lang::Hi, Section::Space) => "अंतरिक्ष",
            (Lang::Hi, Section::City) => "शहर",
            (Lang::Hi, Section::Minimal) => "न्यूनतम",
            (Lang::Hi, Section::Today) => "आज",
            (Lang::Hi, Section::Photos) => "फ़ोटो",

            (Lang::ZhHans, Section::Calm) => "舒缓",
            (Lang::ZhHans, Section::Anime) => "动漫",
            (Lang::ZhHans, Section::Ghibli) => "吉卜力",
            (Lang::ZhHans, Section::Nature) => "自然",
            (Lang::ZhHans, Section::Space) => "太空",
            (Lang::ZhHans, Section::City) => "城市",
            (Lang::ZhHans, Section::Minimal) => "极简",
            (Lang::ZhHans, Section::Today) => "今天",
            (Lang::ZhHans, Section::Photos) => "照片",

            (Lang::ZhHant, Section::Calm) => "舒緩",
            (Lang::ZhHant, Section::Anime) => "動漫",
            (Lang::ZhHant, Section::Ghibli) => "吉卜力",
            (Lang::ZhHant, Section::Nature) => "自然",
            (Lang::ZhHant, Section::Space) => "太空",
            (Lang::ZhHant, Section::City) => "城市",
            (Lang::ZhHant, Section::Minimal) => "極簡",
            (Lang::ZhHant, Section::Today) => "今天",
            (Lang::ZhHant, Section::Photos) => "照片",
        }
    }

    pub fn yours(self) -> &'static str {
        match self {
            Lang::En => "Your wallpaper",
            Lang::Es => "Tu fondo",
            Lang::PtBr => "Seu papel de parede",
            Lang::De => "Dein Hintergrund",
            Lang::Fr => "Votre fond d'écran",
            Lang::Tr => "Kendi duvar kağıdınız",
            Lang::Ru => "Ваши обои",
            Lang::Ja => "元の壁紙",
            Lang::Ko => "내 배경 화면",
            Lang::Vi => "Hình nền của bạn",
            Lang::Hi => "आपका वॉलपेपर",
            Lang::ZhHans => "你的壁纸",
            Lang::ZhHant => "你的桌布",
        }
    }

    pub fn daily(self) -> &'static str {
        match self {
            Lang::En => "Daily",
            Lang::Es => "Diario",
            Lang::PtBr => "Diário",
            Lang::De => "Täglich",
            Lang::Fr => "Quotidien",
            Lang::Tr => "Günlük",
            Lang::Ru => "Ежедн.",
            Lang::Ja => "毎日",
            Lang::Ko => "매일",
            Lang::Vi => "Mỗi ngày",
            Lang::Hi => "दैनिक",
            Lang::ZhHans => "每日",
            Lang::ZhHant => "每日",
        }
    }

    pub fn daily_tip(self) -> &'static str {
        match self {
            Lang::En => "Auto-change daily",
            Lang::Es => "Cambiar cada día",
            Lang::PtBr => "Mudar automaticamente todos os dias",
            Lang::De => "Täglich automatisch wechseln",
            Lang::Fr => "Changer chaque jour automatiquement",
            Lang::Tr => "Her gün otomatik değiştir",
            Lang::Ru => "Менять автоматически каждый день",
            Lang::Ja => "毎日自動で変更",
            Lang::Ko => "매일 자동 변경",
            Lang::Vi => "Tự động đổi mỗi ngày",
            Lang::Hi => "प्रतिदिन स्वतः बदलें",
            Lang::ZhHans => "每天自动更换",
            Lang::ZhHant => "每天自動更換",
        }
    }

    pub fn refresh(self) -> &'static str {
        match self {
            Lang::En => "Refresh",
            Lang::Es => "Actualizar",
            Lang::PtBr => "Atualizar",
            Lang::De => "Neu laden",
            Lang::Fr => "Actualiser",
            Lang::Tr => "Yenile",
            Lang::Ru => "Обновить",
            Lang::Ja => "更新",
            Lang::Ko => "새로고침",
            Lang::Vi => "Làm mới",
            Lang::Hi => "रीफ़्रेश",
            Lang::ZhHans => "刷新",
            Lang::ZhHant => "重新整理",
        }
    }

    pub fn open_folder(self) -> &'static str {
        match self {
            Lang::En => "Folder",
            Lang::Es => "Carpeta",
            Lang::PtBr => "Pasta",
            Lang::De => "Ordner",
            Lang::Fr => "Dossier",
            Lang::Tr => "Klasör",
            Lang::Ru => "Папка",
            Lang::Ja => "フォルダー",
            Lang::Ko => "폴더",
            Lang::Vi => "Thư mục",
            Lang::Hi => "फ़ोल्डर",
            Lang::ZhHans => "文件夹",
            Lang::ZhHant => "資料夾",
        }
    }

    pub fn loading(self) -> &'static str {
        match self {
            Lang::En => "Loading wallpapers…",
            Lang::Es => "Cargando fondos…",
            Lang::PtBr => "Carregando papéis de parede…",
            Lang::De => "Hintergründe werden geladen…",
            Lang::Fr => "Chargement des fonds…",
            Lang::Tr => "Duvar kağıtları yükleniyor…",
            Lang::Ru => "Загрузка обоев…",
            Lang::Ja => "壁紙を読み込み中…",
            Lang::Ko => "배경 화면 불러오는 중…",
            Lang::Vi => "Đang tải hình nền…",
            Lang::Hi => "वॉलपेपर लोड हो रहे हैं…",
            Lang::ZhHans => "正在加载壁纸…",
            Lang::ZhHant => "正在載入桌布…",
        }
    }

    pub fn applying(self) -> &'static str {
        match self {
            Lang::En => "Applying wallpaper…",
            Lang::Es => "Aplicando fondo…",
            Lang::PtBr => "Aplicando papel de parede…",
            Lang::De => "Hintergrund wird angewendet…",
            Lang::Fr => "Application du fond…",
            Lang::Tr => "Duvar kağıdı uygulanıyor…",
            Lang::Ru => "Применение обоев…",
            Lang::Ja => "壁紙を適用中…",
            Lang::Ko => "배경 화면 적용 중…",
            Lang::Vi => "Đang áp dụng hình nền…",
            Lang::Hi => "वॉलपेपर लागू हो रहा है…",
            Lang::ZhHans => "正在应用壁纸…",
            Lang::ZhHant => "正在套用桌布…",
        }
    }

    pub fn applied(self) -> &'static str {
        match self {
            Lang::En => "Wallpaper applied",
            Lang::Es => "Fondo aplicado",
            Lang::PtBr => "Papel de parede aplicado",
            Lang::De => "Hintergrund angewendet",
            Lang::Fr => "Fond d'écran appliqué",
            Lang::Tr => "Duvar kağıdı uygulandı",
            Lang::Ru => "Обои применены",
            Lang::Ja => "壁紙を適用しました",
            Lang::Ko => "배경 화면을 적용했습니다",
            Lang::Vi => "Đã áp dụng hình nền",
            Lang::Hi => "वॉलपेपर लागू हो गया",
            Lang::ZhHans => "已应用壁纸",
            Lang::ZhHant => "已套用桌布",
        }
    }

    pub fn restored(self) -> &'static str {
        match self {
            Lang::En => "Original wallpaper restored",
            Lang::Es => "Tu fondo original está de vuelta",
            Lang::PtBr => "Papel de parede original restaurado",
            Lang::De => "Ursprünglicher Hintergrund wiederhergestellt",
            Lang::Fr => "Fond d'écran d'origine restauré",
            Lang::Tr => "Orijinal duvar kağıdı geri yüklendi",
            Lang::Ru => "Исходные обои восстановлены",
            Lang::Ja => "元の壁紙に戻しました",
            Lang::Ko => "원본 배경 화면으로 복원했습니다",
            Lang::Vi => "Đã khôi phục hình nền gốc",
            Lang::Hi => "मूल वॉलपेपर बहाल हो गया",
            Lang::ZhHans => "已恢复原始壁纸",
            Lang::ZhHant => "已還原原始桌布",
        }
    }

    pub fn current(self) -> &'static str {
        match self {
            Lang::En => "Active",
            Lang::Es => "Activo",
            Lang::PtBr => "Ativo",
            Lang::De => "Aktiv",
            Lang::Fr => "Actif",
            Lang::Tr => "Aktif",
            Lang::Ru => "Актив.",
            Lang::Ja => "使用中",
            Lang::Ko => "적용됨",
            Lang::Vi => "Đang dùng",
            Lang::Hi => "सक्रिय",
            Lang::ZhHans => "当前",
            Lang::ZhHant => "使用中",
        }
    }

    pub fn click_to_apply(self) -> &'static str {
        match self {
            Lang::En => "Click to apply",
            Lang::Es => "Clic para aplicar",
            Lang::PtBr => "Clique para aplicar",
            Lang::De => "Zum Anwenden klicken",
            Lang::Fr => "Cliquer pour appliquer",
            Lang::Tr => "Uygulamak için tıkla",
            Lang::Ru => "Нажмите, чтобы применить",
            Lang::Ja => "クリックして適用",
            Lang::Ko => "클릭하여 적용",
            Lang::Vi => "Nhấp để áp dụng",
            Lang::Hi => "लागू करने के लिए क्लिक करें",
            Lang::ZhHans => "点击应用",
            Lang::ZhHant => "點擊套用",
        }
    }

    pub fn no_pictures(self) -> &'static str {
        match self {
            Lang::En => "No wallpapers loaded yet.",
            Lang::Es => "No hay fondos cargados todavía.",
            Lang::PtBr => "Nenhum papel de parede carregado ainda.",
            Lang::De => "Noch keine Hintergründe geladen.",
            Lang::Fr => "Aucun fond d'écran chargé pour l'instant.",
            Lang::Tr => "Henüz duvar kağıdı yüklenmedi.",
            Lang::Ru => "Обои пока не загружены.",
            Lang::Ja => "まだ壁紙がありません。",
            Lang::Ko => "아직 불러온 배경 화면이 없습니다.",
            Lang::Vi => "Chưa tải được hình nền nào.",
            Lang::Hi => "अभी कोई वॉलपेपर लोड नहीं हुआ।",
            Lang::ZhHans => "暂无已加载的壁纸。",
            Lang::ZhHant => "尚無已載入的桌布。",
        }
    }

    pub fn retry(self) -> &'static str {
        match self {
            Lang::En => "Retry",
            Lang::Es => "Reintentar",
            Lang::PtBr => "Tentar novamente",
            Lang::De => "Erneut versuchen",
            Lang::Fr => "Réessayer",
            Lang::Tr => "Yeniden dene",
            Lang::Ru => "Повторить",
            Lang::Ja => "再試行",
            Lang::Ko => "다시 시도",
            Lang::Vi => "Thử lại",
            Lang::Hi => "पुनः प्रयास करें",
            Lang::ZhHans => "重试",
            Lang::ZhHant => "重試",
        }
    }

    pub fn err_offline(self) -> &'static str {
        match self {
            Lang::En => "The picture service didn't answer",
            Lang::Es => "El servicio de imágenes no respondió",
            Lang::PtBr => "O serviço de imagens não respondeu",
            Lang::De => "Der Bilderdienst antwortet nicht",
            Lang::Fr => "Le service d'images ne répond pas",
            Lang::Tr => "Resim hizmeti yanıt vermedi",
            Lang::Ru => "Сервис изображений не ответил",
            Lang::Ja => "画像サービスから応答がありません",
            Lang::Ko => "사진 서비스가 응답하지 않습니다",
            Lang::Vi => "Dịch vụ ảnh không phản hồi",
            Lang::Hi => "चित्र सेवा ने जवाब नहीं दिया",
            Lang::ZhHans => "图片服务无响应",
            Lang::ZhHant => "圖片服務沒有回應",
        }
    }

    pub fn err_not_set(self) -> &'static str {
        match self {
            Lang::En => "Windows didn't take the picture",
            Lang::Es => "Windows no aceptó la imagen",
            Lang::PtBr => "O Windows não aceitou a imagem",
            Lang::De => "Windows hat das Bild nicht angenommen",
            Lang::Fr => "Windows n'a pas accepté l'image",
            Lang::Tr => "Windows resmi kabul etmedi",
            Lang::Ru => "Windows не приняла изображение",
            Lang::Ja => "Windows に画像が受け入れられませんでした",
            Lang::Ko => "Windows에서 사진을 적용하지 않았습니다",
            Lang::Vi => "Windows không nhận ảnh",
            Lang::Hi => "Windows ने चित्र स्वीकार नहीं किया",
            Lang::ZhHans => "Windows 未接受该图片",
            Lang::ZhHant => "Windows 未接受該圖片",
        }
    }

    pub fn err_not_kept(self) -> &'static str {
        match self {
            Lang::En => "Couldn't keep a copy of your own wallpaper, so nothing was changed",
            Lang::Es => "No se pudo guardar una copia de tu fondo de pantalla, así que no se cambió nada",
            Lang::PtBr => "Não foi possível guardar uma cópia do seu papel de parede, então nada foi alterado",
            Lang::De => "Ihr Hintergrund konnte nicht gesichert werden, daher wurde nichts geändert",
            Lang::Fr => "Impossible de conserver une copie de votre fond d'écran : rien n'a été modifié",
            Lang::Tr => "Kendi duvar kağıdınızın kopyası saklanamadı, bu yüzden hiçbir şey değiştirilmedi",
            Lang::Ru => "Не удалось сохранить копию ваших обоев, поэтому ничего не изменено",
            Lang::Ja => "元の壁紙のコピーを保存できなかったため、何も変更していません",
            Lang::Ko => "현재 배경 화면의 사본을 보관할 수 없어 아무것도 변경하지 않았습니다",
            Lang::Vi => "Không thể lưu bản sao hình nền của bạn nên chưa có gì thay đổi",
            Lang::Hi => "आपके अपने वॉलपेपर की कॉपी नहीं रखी जा सकी, इसलिए कुछ नहीं बदला गया",
            Lang::ZhHans => "无法保留你自己的壁纸副本，因此未做任何更改",
            Lang::ZhHant => "無法保留你自己的桌布副本，因此未做任何更改",
        }
    }

    pub fn err_no_yours(self) -> &'static str {
        match self {
            Lang::En => "There is no wallpaper of your own to go back to",
            Lang::Es => "No hay ningún fondo de pantalla tuyo al que volver",
            Lang::PtBr => "Não há um papel de parede seu para voltar",
            Lang::De => "Kein eigener Hintergrund zum Wiederherstellen",
            Lang::Fr => "Aucun fond d'écran personnel à restaurer",
            Lang::Tr => "Geri dönülecek kendi duvar kağıdınız yok",
            Lang::Ru => "Нет ваших собственных обоев, чтобы вернуться к ним",
            Lang::Ja => "戻せる元の壁紙がありません",
            Lang::Ko => "되돌릴 기존 배경 화면이 없습니다",
            Lang::Vi => "Không có hình nền riêng của bạn để quay lại",
            Lang::Hi => "वापस जाने के लिए आपका अपना कोई वॉलपेपर नहीं है",
            Lang::ZhHans => "没有可恢复的你自己的壁纸",
            Lang::ZhHant => "沒有可還原的你自己的桌布",
        }
    }

    pub fn err_save(self) -> &'static str {
        match self {
            Lang::En => "Couldn't save the picture",
            Lang::Es => "No se pudo guardar la imagen",
            Lang::PtBr => "Não foi possível salvar a imagem",
            Lang::De => "Bild konnte nicht gespeichert werden",
            Lang::Fr => "Impossible d'enregistrer l'image",
            Lang::Tr => "Resim kaydedilemedi",
            Lang::Ru => "Не удалось сохранить изображение",
            Lang::Ja => "画像を保存できませんでした",
            Lang::Ko => "사진을 저장할 수 없습니다",
            Lang::Vi => "Không thể lưu ảnh",
            Lang::Hi => "चित्र सहेजा नहीं जा सका",
            Lang::ZhHans => "无法保存图片",
            Lang::ZhHant => "無法儲存圖片",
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

    /// Localize generic material names; preserve product names and other locales.
    pub fn material_acrylic(self) -> &'static str {
        match self {
            Lang::Ko => "아크릴",
            _ => "Acrylic",
        }
    }

    pub fn material_solid(self) -> &'static str {
        match self {
            Lang::Ko => "단색",
            _ => "Solid",
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_bcp47_tags_and_chinese_scripts() {
        assert_eq!(Lang::from_code("en"), Lang::En);
        assert_eq!(Lang::from_code("es-419"), Lang::Es);
        assert_eq!(Lang::from_code("pt-BR"), Lang::PtBr);
        assert_eq!(Lang::from_code("de-DE"), Lang::De);
        assert_eq!(Lang::from_code("fr-FR"), Lang::Fr);
        assert_eq!(Lang::from_code("tr"), Lang::Tr);
        assert_eq!(Lang::from_code("ru-RU"), Lang::Ru);
        assert_eq!(Lang::from_code("ja"), Lang::Ja);
        assert_eq!(Lang::from_code("ko-KR"), Lang::Ko);
        assert_eq!(Lang::from_code("vi"), Lang::Vi);
        assert_eq!(Lang::from_code("hi-IN"), Lang::Hi);
        assert_eq!(Lang::from_code("zh-Hans"), Lang::ZhHans);
        assert_eq!(Lang::from_code("zh-CN"), Lang::ZhHans);
        assert_eq!(Lang::from_code("zh-Hant"), Lang::ZhHant);
        assert_eq!(Lang::from_code("zh-TW"), Lang::ZhHant);
        assert_eq!(Lang::from_code("xx-unknown"), Lang::En);
    }

    #[test]
    fn korean_material_labels_and_error_keys_follow_current_language() {
        let ko = Lang::from_code("ko_KR");
        assert_eq!(ko.material_acrylic(), "아크릴");
        assert_eq!(ko.material_solid(), "단색");
        assert_eq!(Lang::En.material_acrylic(), "Acrylic");
        assert_eq!(Lang::En.material_solid(), "Solid");
        for key in ["offline", "not_set", "not_kept", "no_yours", "save"] {
            assert_ne!(ko.translate_error(key), Lang::En.translate_error(key));
            assert!(ko.translate_error(key).chars().any(|c| ('가'..='힣').contains(&c)));
        }
        assert_eq!(ko.translate_error("raw error"), "raw error");
        for status in [Status::Applying, Status::Applied, Status::Restored] {
            assert_ne!(status.label(ko), status.label(Lang::En));
            assert!(status.label(ko).chars().any(|c| ('가'..='힣').contains(&c)));
        }
    }

    #[test]
    fn every_language_has_non_empty_labels() {
        for lang in [
            Lang::En,
            Lang::Es,
            Lang::PtBr,
            Lang::De,
            Lang::Fr,
            Lang::Tr,
            Lang::Ru,
            Lang::Ja,
            Lang::Ko,
            Lang::Vi,
            Lang::Hi,
            Lang::ZhHans,
            Lang::ZhHant,
        ] {
            for s in crate::wallpaper::sources::SECTIONS {
                assert!(!lang.section(s).is_empty());
            }
            assert!(!lang.yours().is_empty());
            assert!(!lang.daily().is_empty());
            assert!(!lang.refresh().is_empty());
            assert!(!lang.open_folder().is_empty());
            assert!(!lang.current().is_empty());
            assert!(!lang.retry().is_empty());
        }
    }
}
