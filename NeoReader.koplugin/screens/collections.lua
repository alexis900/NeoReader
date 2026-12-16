-- NeoReader Collections list screen.

local Device = require("device")
local InputContainer = require("ui/widget/container/inputcontainer")
local ReadCollection = require("readcollection")

local Layout = require("components/layout")
local Tokens = require("theme/tokens")
local _ = require("i18n")

local Screen = Device.screen

local Collections = InputContainer:extend{
    covers_fullscreen = true,
}

function Collections:init()
    self.dimen = Screen:getSize()
    self.show_parent = self

    local content_w = Screen:getWidth() - 2 * Tokens.margin
    local group = Layout.vertical("left")

    local names = {}
    local coll = ReadCollection.coll or {}
    for name in pairs(coll) do
        table.insert(names, name)
    end
    table.sort(names, function(a, b)
        local oa = (ReadCollection.coll_settings[a] and ReadCollection.coll_settings[a].order) or 999
        local ob = (ReadCollection.coll_settings[b] and ReadCollection.coll_settings[b].order) or 999
        if oa == ob then return a < b end
        return oa < ob
    end)

    local summary = #names == 1 and _("collections.count_one")
        or _("collections.count_many", #names)
    Layout.header(group, content_w, _("collections.title"), summary)
    table.insert(group, Layout.span(Tokens.space_lg))

    if #names == 0 then
        table.insert(group, Layout.text(_("collections.empty"), Tokens.font_body, false, content_w))
    else
        for i, name in ipairs(names) do
            if i > 6 then break end
            local count = 0
            for _ in pairs(coll[name] or {}) do count = count + 1 end
            table.insert(group, Layout.button(
                string.format("%s  (%d)", name, count),
                content_w,
                function()
                    if self.on_open_collection then
                        self.on_open_collection(name)
                    end
                end,
                { show_parent = self, padding = Tokens.button_padding_sm, font_size = Tokens.button_font_size_sm }
            ))
            table.insert(group, Layout.span(Tokens.space_sm))
        end
        if #names > 6 then
            table.insert(group, Layout.text(
                _("collections.more", #names - 6),
                Tokens.font_meta, false, content_w))
        end
    end

    table.insert(group, Layout.span(Tokens.space_lg))
    table.insert(group, Layout.button(_("common.back"), content_w, function()
        if self.on_back then self.on_back() end
    end, { show_parent = self }))

    self[1] = Layout.screen(group)
end

return Collections
