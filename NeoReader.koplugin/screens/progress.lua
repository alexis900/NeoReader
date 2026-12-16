-- NeoReader Progress screen: recent reading progress from KOReader data.

local Device = require("device")
local InputContainer = require("ui/widget/container/inputcontainer")

local Layout = require("components/layout")
local ProgressService = require("services/progress")
local Tokens = require("theme/tokens")

local Screen = Device.screen

local Progress = InputContainer:extend{
    covers_fullscreen = true,
}

function Progress:init()
    self.dimen = Screen:getSize()
    self.show_parent = self

    local content_w = Screen:getWidth() - 2 * Tokens.margin
    local group = Layout.vertical("left")
    local data = ProgressService.getData(6)

    local summary = data.total == 1 and "1 libro en el historial"
        or string.format("%d libros en el historial", data.total)
    Layout.header(group, content_w, "Progreso", summary)
    table.insert(group, Layout.span(Tokens.space_lg))

    if #data.items == 0 then
        table.insert(group, Layout.text("Todavía no hay lecturas registradas.", Tokens.font_body, false, content_w))
    else
        for _, item in ipairs(data.items) do
            local label = item.title
            if item.progress then
                label = string.format("%s  —  %d%%", item.title, item.progress)
            else
                label = item.title .. "  —  sin progreso"
            end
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
    table.insert(group, Layout.button("Volver", content_w, function()
        if self.on_back then self.on_back() end
    end, { show_parent = self }))

    self[1] = Layout.screen(group)
end

return Progress
