-- Read-only progress adapter over ReadHistory + DocSettings.

local lfs = require("libs/libkoreader-lfs")
local _ = require("i18n")

local M = {}

local function basenameWithoutExtension(name)
    if not name then return _("common.book") end
    return (name:gsub("%.[^%.]+$", ""))
end

local function readProgress(file)
    local ok_ds, DocSettings = pcall(require, "docsettings")
    if not ok_ds or not DocSettings then return nil end
    local ok_open, doc_settings = pcall(function()
        return DocSettings:open(file)
    end)
    if not ok_open or not doc_settings then return nil end
    local p = doc_settings:readSetting("percent_finished")
    if type(p) ~= "number" then return nil end
    if p <= 1 then p = p * 100 end
    return math.floor(p + 0.5)
end

function M.getData(limit)
    limit = limit or 6
    local items = {}
    local total = 0
    local ok_history, ReadHistory = pcall(require, "readhistory")
    if ok_history and ReadHistory and ReadHistory.hist then
        for _, item in ipairs(ReadHistory.hist) do
            if item.file and lfs.attributes(item.file, "mode") == "file" then
                total = total + 1
                if #items < limit then
                    table.insert(items, {
                        file = item.file,
                        title = basenameWithoutExtension(item.text),
                        progress = readProgress(item.file),
                    })
                end
            end
        end
    end
    return { total = total, items = items }
end

return M
