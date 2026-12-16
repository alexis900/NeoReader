-- NeoReader internationalisation.
-- Follows KOReader's language setting (`language` in settings.reader.lua) and
-- falls back to Spanish. Catalogs live in locale/<lang>.json and are decoded
-- with KOReader's bundled JSON module. `NEOREADER_LANGUAGE` is a development
-- override used for automated screenshot tests.

local I18n = {
    default_language = "es",
    loaded_catalogs = {},
}

local function pluginDirectory()
    local info = debug.getinfo(1, "S")
    local source = info and info.source or ""
    if source:sub(1, 1) == "@" then
        source = source:sub(2)
    end
    local dir = source:match("^(.*)[/\\][^/\\]+$")
    return dir or "."
end

local PLUGIN_DIR = pluginDirectory()
local LOCALE_DIR = PLUGIN_DIR .. "/locale"

local function normalizeLanguage(lang)
    if type(lang) ~= "string" then return nil end
    local prefix = lang:lower():match("^(%a%a)")
    if prefix == "en" then return "en" end
    if prefix == "es" then return "es" end
    return nil
end

local function loadCatalog(language)
    local cached = I18n.loaded_catalogs[language]
    if cached ~= nil then
        return cached or nil
    end

    local path = LOCALE_DIR .. "/" .. language .. ".json"
    local file = io.open(path, "rb")
    if not file then
        I18n.loaded_catalogs[language] = false
        return nil
    end
    local content = file:read("*a")
    file:close()

    local ok_json, json = pcall(require, "json")
    if not ok_json or not json or not json.decode then
        I18n.loaded_catalogs[language] = false
        return nil
    end
    local ok_decode, data = pcall(json.decode, content)
    if not ok_decode or type(data) ~= "table" then
        I18n.loaded_catalogs[language] = false
        return nil
    end
    I18n.loaded_catalogs[language] = data
    return data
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
    local catalog = loadCatalog(language)
    local fallback = loadCatalog(I18n.default_language)
    local text = (catalog and catalog[key]) or (fallback and fallback[key]) or key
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
