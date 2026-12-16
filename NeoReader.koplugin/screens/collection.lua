-- NeoReader collection detail screen.

local Device = require("device")
local InputContainer = require("ui/widget/container/inputcontainer")
local ReadCollection = require("readcollection")
local lfs = require("libs/libkoreader-lfs")

local Layout = require("components/layout")
local Tokens = require("theme/tokens")
local _ = require("i18n")

local Screen = Device.screen

local Collection = InputContainer:extend{
    covers_fullscreen = true,
}

local function titleOf(item)
    local text = item.text or (item.file and item.file:match("([^/]+)$")) or _("common.book")
    return (text:gsub("%.[^%.]+$", ""))
end

function Collection:init()
    self.dimen = Screen:getSize()
    self.show_parent = self

    local content_w = Screen:getWidth() - 2 * Tokens.margin
    local group = Layout.vertical("left")
    local name = self.collection_name or ""

    local items = {}
    local ok, ordered = pcall(function()
        return ReadCollection:getOrderedCollection(name)
    end)
    if ok and ordered then
        for _, item in ipairs(ordered) do
            if item.file and lfs.attributes(item.file, "mode") == "file" then
                table.insert(items, item)
            end
        end
    end

    local summary = #items == 1 and _("collection.count_one")
        or _("collection.count_many", #items)
    Layout.header(group, content_w, name, summary)
    table.insert(group, Layout.span(Tokens.space_lg))

    if #items == 0 then
        table.insert(group, Layout.text(_("collection.empty"), Tokens.font_body, false, content_w))
    else
        for i, item in ipairs(items) do
            if i > 6 then break end
            table.insert(group, Layout.button(
                titleOf(item),
                content_w,
                function()
                    if self.on_open_book then
                        self.on_open_book(item.file)
                    end
                end,
                { show_parent = self, padding = Tokens.button_padding_sm, font_size = Tokens.button_font_size_sm }
            ))
            table.insert(group, Layout.span(Tokens.space_sm))
        end
        if #items > 6 then
            table.insert(group, Layout.text(
                _("collection.more", #items - 6),
                Tokens.font_meta, false, content_w))
        end
    end

    table.insert(group, Layout.span(Tokens.space_lg))
    table.insert(group, Layout.button(_("common.back"), content_w, function()
        if self.on_back then self.on_back() end
    end, { show_parent = self }))

    self[1] = Layout.screen(group)
end

return Collection
