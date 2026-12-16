-- NeoReader internationalisation.
-- Follows KOReader's language setting (`language` in settings.reader.lua) and
-- falls back to Spanish. `NEOREADER_LANGUAGE` is a development override used
-- for automated screenshot tests.

local I18n = {
    default_language = "es",
    catalogs = {
        es = {
            ["app.description"] = "Interfaz Neo minimalista para KOReader",
            ["menu.open_neoreader"] = "Abrir NeoReader",

            ["common.back"] = "Volver",
            ["common.book"] = "Libro",

            ["home.tagline"] = "Lectura sin ruido",
            ["home.continue_reading"] = "CONTINUAR LEYENDO",
            ["home.read_percent"] = "KOReader · %d%% leído",
            ["home.open_book"] = "Abrir libro",
            ["home.no_recent"] = "Todavía no hay libros abiertos en KOReader.",
            ["home.explore"] = "EXPLORAR",
            ["home.library"] = "Biblioteca",
            ["home.collections"] = "Colecciones",
            ["home.progress"] = "Progreso",
            ["home.bookmarks"] = "Marcadores",
            ["home.settings"] = "Ajustes",
            ["home.history_stats"] = "Historial: %d · Colecciones: %d",
            ["home.footer"] = "NeoReader %s · %dx%d",

            ["settings.title"] = "Ajustes",
            ["settings.autostart"] = "Autoarranque NeoReader: %s",
            ["settings.night_mode"] = "Modo noche: %s",
            ["settings.enabled"] = "activado",
            ["settings.disabled"] = "desactivado",
            ["settings.device"] = "Dispositivo",
            ["settings.screen"] = "Pantalla",
            ["settings.engine"] = "Motor",
            ["settings.theme"] = "Tema",
            ["settings.theme_value"] = "Neo B/N",
            ["settings.controls"] = "CONTROL",

            ["library.title"] = "Biblioteca",

            ["collections.title"] = "Colecciones",
            ["collections.count_one"] = "1 colección",
            ["collections.count_many"] = "%d colecciones",
            ["collections.empty"] = "No hay colecciones todavía.",
            ["collections.more"] = "Y %d colecciones más.",

            ["collection.empty"] = "Esta colección está vacía.",
            ["collection.count_one"] = "1 libro",
            ["collection.count_many"] = "%d libros",
            ["collection.more"] = "Y %d libros más.",

            ["progress.title"] = "Progreso",
            ["progress.history_one"] = "1 libro en el historial",
            ["progress.history_many"] = "%d libros en el historial",
            ["progress.empty"] = "Todavía no hay lecturas registradas.",
            ["progress.percent"] = "%s  —  %d%%",
            ["progress.no_progress"] = "%s  —  sin progreso",

            ["bookmarks.title"] = "Marcadores",
            ["bookmarks.history_one"] = "1 anotación en el historial",
            ["bookmarks.history_many"] = "%d anotaciones en el historial",
            ["bookmarks.empty"] = "No hay anotaciones guardadas en los libros del historial.",
            ["bookmarks.count_one"] = "%s  —  1 anotación",
            ["bookmarks.count_many"] = "%s  —  %d anotaciones",
        },
        en = {
            ["app.description"] = "Minimalist Neo interface for KOReader",
            ["menu.open_neoreader"] = "Open NeoReader",

            ["common.back"] = "Back",
            ["common.book"] = "Book",

            ["home.tagline"] = "Reading without noise",
            ["home.continue_reading"] = "CONTINUE READING",
            ["home.read_percent"] = "KOReader · %d%% read",
            ["home.open_book"] = "Open book",
            ["home.no_recent"] = "No books opened in KOReader yet.",
            ["home.explore"] = "EXPLORE",
            ["home.library"] = "Library",
            ["home.collections"] = "Collections",
            ["home.progress"] = "Progress",
            ["home.bookmarks"] = "Bookmarks",
            ["home.settings"] = "Settings",
            ["home.history_stats"] = "History: %d · Collections: %d",
            ["home.footer"] = "NeoReader %s · %dx%d",

            ["settings.title"] = "Settings",
            ["settings.autostart"] = "NeoReader autostart: %s",
            ["settings.night_mode"] = "Night mode: %s",
            ["settings.enabled"] = "enabled",
            ["settings.disabled"] = "disabled",
            ["settings.device"] = "Device",
            ["settings.screen"] = "Screen",
            ["settings.engine"] = "Engine",
            ["settings.theme"] = "Theme",
            ["settings.theme_value"] = "Neo B/W",
            ["settings.controls"] = "CONTROLS",

            ["library.title"] = "Library",

            ["collections.title"] = "Collections",
            ["collections.count_one"] = "1 collection",
            ["collections.count_many"] = "%d collections",
            ["collections.empty"] = "No collections yet.",
            ["collections.more"] = "And %d more collections.",

            ["collection.empty"] = "This collection is empty.",
            ["collection.count_one"] = "1 book",
            ["collection.count_many"] = "%d books",
            ["collection.more"] = "And %d more books.",

            ["progress.title"] = "Progress",
            ["progress.history_one"] = "1 book in history",
            ["progress.history_many"] = "%d books in history",
            ["progress.empty"] = "No reading history yet.",
            ["progress.percent"] = "%s  —  %d%%",
            ["progress.no_progress"] = "%s  —  no progress",

            ["bookmarks.title"] = "Bookmarks",
            ["bookmarks.history_one"] = "1 annotation in history",
            ["bookmarks.history_many"] = "%d annotations in history",
            ["bookmarks.empty"] = "No saved annotations in history books.",
            ["bookmarks.count_one"] = "%s  —  1 annotation",
            ["bookmarks.count_many"] = "%s  —  %d annotations",
        },
    },
}

local function normalizeLanguage(lang)
    if type(lang) ~= "string" then return nil end
    local prefix = lang:lower():match("^(%a%a)")
    if prefix == "en" then return "en" end
    if prefix == "es" then return "es" end
    return nil
end

function I18n.getLanguage()
    local env_lang = normalizeLanguage(os.getenv("NEOREADER_LANGUAGE"))
    if env_lang then return env_lang end
    local ok, lang = pcall(function()
        if _G.G_reader_settings and _G.G_reader_settings.readSetting then
            return _G.G_reader_settings:readSetting("language")
        end
    end)
    if ok then
        local detected = normalizeLanguage(lang)
        if detected then return detected end
    end
    return I18n.default_language
end

function I18n.t(key, ...)
    local language = I18n.getLanguage()
    local catalog = I18n.catalogs[language] or I18n.catalogs[I18n.default_language]
    local fallback = I18n.catalogs[I18n.default_language]
    local text = catalog[key] or fallback[key] or key
    if select("#", ...) > 0 then
        return string.format(text, ...)
    end
    return text
end

function I18n.translate(key, ...)
    return I18n.t(key, ...)
end

return setmetatable(I18n, {
    __call = function(_, key, ...)
        return I18n.t(key, ...)
    end,
})
