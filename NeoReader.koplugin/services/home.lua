-- Read-only data adapter for NeoReader Home.
-- Reuses KOReader's ReadHistory, ReadCollection and DocSettings.

local M = {}

local _ = require("i18n")

local function basenameWithoutExtension(name)
    if not name then return _("common.book") end
    return (name:gsub("%.[^%.]+$", ""))
end

function M.getData()
    local data = {
        history_count = 0,
        collection_count = 0,
        last = nil,
    }

    local ok_history, ReadHistory = pcall(require, "readhistory")
    if ok_history and ReadHistory and ReadHistory.hist then
        data.history_count = #ReadHistory.hist
        for _, item in ipairs(ReadHistory.hist) do
            if item.file and not item.dim then
                local title = basenameWithoutExtension(item.text)
                local progress = nil
                local ok_ds, DocSettings = pcall(require, "docsettings")
                if ok_ds and DocSettings then
                    local ok_open, doc_settings = pcall(function()
                        return DocSettings:open(item.file)
                    end)
                    if ok_open and doc_settings then
                        local p = doc_settings:readSetting("percent_finished")
                        if type(p) == "number" then
                            if p <= 1 then p = p * 100 end
                            progress = math.floor(p + 0.5)
                        end
                    end
                end
                data.last = {
                    file = item.file,
                    title = title,
                    filename = item.text,
                    progress = progress,
                }
                break
            end
        end
    end

    local ok_coll, ReadCollection = pcall(require, "readcollection")
    if ok_coll and ReadCollection and type(ReadCollection.coll) == "table" then
        for _ in pairs(ReadCollection.coll) do
            data.collection_count = data.collection_count + 1
        end
    end

    return data
end

return M
