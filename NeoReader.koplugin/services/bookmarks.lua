-- Read-only bookmarks/annotations adapter over ReadHistory + DocSettings.

local lfs = require("libs/libkoreader-lfs")
local _ = require("i18n")

local M = {}

local function basenameWithoutExtension(name)
    if not name then return _("common.book") end
    return (name:gsub("%.[^%.]+$", ""))
end

function M.getData(limit)
    limit = limit or 8
    local items = {}
    local total_annotations = 0
    local ok_history, ReadHistory = pcall(require, "readhistory")
    if not ok_history or not ReadHistory or not ReadHistory.hist then
        return { items = items, total_annotations = 0 }
    end
    local ok_ds, DocSettings = pcall(require, "docsettings")
    if not ok_ds or not DocSettings then
        return { items = items, total_annotations = 0 }
    end
    for _, item in ipairs(ReadHistory.hist) do
        if #items >= limit then break end
        if item.file and lfs.attributes(item.file, "mode") == "file" then
            local ok_open, doc_settings = pcall(function()
                return DocSettings:open(item.file)
            end)
            if ok_open and doc_settings then
                local annotations = doc_settings:readSetting("annotations")
                local count = type(annotations) == "table" and #annotations or 0
                if count > 0 then
                    total_annotations = total_annotations + count
                    table.insert(items, {
                        file = item.file,
                        title = basenameWithoutExtension(item.text),
                        count = count,
                    })
                end
            end
        end
    end
    return { items = items, total_annotations = total_annotations }
end

return M
