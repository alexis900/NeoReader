-- NeoReader Bookmarks / annotations overview.

local Device = require("device")
local InputContainer = require("ui/widget/container/inputcontainer")

local BookmarksService = require("services/bookmarks")
local Layout = require("components/layout")
local Tokens = require("theme/tokens")
local _ = require("i18n")

local Screen = Device.screen

local Bookmarks = InputContainer:extend{
    covers_fullscreen = true,
}

function Bookmarks:init()
    self.dimen = Screen:getSize()
    self.show_parent = self

    local content_w = Screen:getWidth() - 2 * Tokens.margin
    local group = Layout.vertical("left")
    local data = BookmarksService.getData(8)

    local summary = data.total_annotations == 1 and _("bookmarks.history_one")
        or _("bookmarks.history_many", data.total_annotations)
    Layout.header(group, content_w, _("bookmarks.title"), summary)
    table.insert(group, Layout.span(Tokens.space_lg))

    if #data.items == 0 then
        table.insert(group, Layout.text(
            _("bookmarks.empty"),
            Tokens.font_body, false, content_w))
    else
        for index, item in ipairs(data.items) do
            local label = item.count == 1 and _("bookmarks.count_one", item.title)
                or _("bookmarks.count_many", item.title, item.count)
            table.insert(group, Layout.button(
                label,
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
    end

    table.insert(group, Layout.span(Tokens.space_lg))
    table.insert(group, Layout.button(_("common.back"), content_w, function()
        if self.on_back then self.on_back() end
    end, { show_parent = self }))

    self[1] = Layout.screen(group)
end

return Bookmarks
