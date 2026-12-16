-- NeoReader Home screen.
-- Minimal black & white E-Ink layout built from KOReader widgets.

local Blitbuffer = require("ffi/blitbuffer")
local Button = require("ui/widget/button")
local Device = require("device")
local Font = require("ui/font")
local FrameContainer = require("ui/widget/container/framecontainer")
local Geom = require("ui/geometry")
local HorizontalGroup = require("ui/widget/horizontalgroup")
local HorizontalSpan = require("ui/widget/horizontalspan")
local InputContainer = require("ui/widget/container/inputcontainer")
local LineWidget = require("ui/widget/linewidget")
local TextWidget = require("ui/widget/textwidget")
local VerticalGroup = require("ui/widget/verticalgroup")
local VerticalSpan = require("ui/widget/verticalspan")

local Tokens = require("theme/tokens")
local HomeService = require("services/home")

local Screen = Device.screen

local Home = InputContainer:extend{
    covers_fullscreen = true,
}

local function text_widget(text, size, bold, max_width)
    return TextWidget:new{
        text = text,
        face = Font:getFace("cfont", size),
        bold = bold or false,
        padding = 0,
        fgcolor = Tokens.fg,
        max_width = max_width,
    }
end

local function neo_button(o)
    return Button:new{
        text = o.text,
        width = o.width,
        callback = o.callback,
        show_parent = o.show_parent,
        bordersize = Tokens.border_thick,
        padding = o.padding or Tokens.button_padding,
        text_font_face = "cfont",
        text_font_size = o.font_size or Tokens.button_font_size,
        text_font_bold = true,
        align = "center",
    }
end

local function action_row(left, right, gap)
    local hg = HorizontalGroup:new{ align = "top" }
    table.insert(hg, left)
    table.insert(hg, HorizontalSpan:new{ width = gap })
    table.insert(hg, right)
    return hg
end

function Home:init()
    self.dimen = Screen:getSize()
    self.show_parent = self
    self:refresh()
end

function Home:refresh()
    if self[1] then
        self[1]:free()
    end
    self.data = HomeService.getData()
    self[1] = self:buildLayout()
end

function Home:buildLayout()
    local screen_w, screen_h = Screen:getWidth(), Screen:getHeight()
    local content_w = screen_w - 2 * Tokens.margin
    local inner_w = content_w - 2 * Tokens.card_padding

    local group = VerticalGroup:new{ align = "left" }

    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })
    table.insert(group, text_widget(Tokens.app_name, Tokens.font_title, true, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_xs })
    table.insert(group, text_widget("Lectura sin ruido", Tokens.font_body, false, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(group, LineWidget:new{
        dimen = Geom:new{ w = content_w, h = Tokens.border_thick },
        background = Tokens.fg,
        style = "solid",
    })
    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })

    -- Continue reading card
    table.insert(group, text_widget("CONTINUAR LEYENDO", Tokens.font_section, true, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })

    local card_group = VerticalGroup:new{ align = "left" }
    local last = self.data.last
    if last then
        table.insert(card_group, text_widget(last.title, Tokens.font_card_title, true, inner_w))
        table.insert(card_group, VerticalSpan:new{ width = Tokens.space_xs })
        local meta = "KOReader"
        if last.progress then
            meta = meta .. " · " .. tostring(last.progress) .. "% leído"
        end
        table.insert(card_group, text_widget(meta, Tokens.font_meta, false, inner_w))
        table.insert(card_group, VerticalSpan:new{ width = Tokens.space_sm })
        table.insert(card_group, neo_button{
            text = "Abrir libro",
            width = inner_w,
            show_parent = self,
            callback = function()
                if self.on_open_book then
                    self.on_open_book(last.file)
                end
            end,
        })
    else
        table.insert(card_group, text_widget(
            "Todavía no hay libros abiertos en KOReader.", Tokens.font_body, false, inner_w))
    end

    local card = FrameContainer:new{
        width = content_w,
        padding = Tokens.card_padding,
        margin = 0,
        bordersize = Tokens.border,
        color = Tokens.fg,
        background = Tokens.bg,
        allow_mirroring = true,
        card_group,
    }
    table.insert(group, card)
    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })

    -- Quick actions (2-column grid)
    table.insert(group, text_widget("EXPLORAR", Tokens.font_section, true, content_w))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })
    local half_w = math.floor((content_w - Tokens.grid_gap) / 2)
    local function action_button(label, callback)
        local opts = {
            text = label,
            width = half_w,
            show_parent = self,
            padding = Tokens.button_padding_sm,
            font_size = Tokens.button_font_size_sm,
            callback = callback,
        }
        return neo_button(opts)
    end
    table.insert(group, action_row(
        action_button("Biblioteca", function()
            if self.on_open_library then self.on_open_library() end
        end),
        action_button("Colecciones", function()
            if self.on_open_collections then self.on_open_collections() end
        end),
        Tokens.grid_gap
    ))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })
    table.insert(group, action_row(
        action_button("Progreso", function()
            if self.on_open_progress then self.on_open_progress() end
        end),
        action_button("Marcadores", function()
            if self.on_open_bookmarks then self.on_open_bookmarks() end
        end),
        Tokens.grid_gap
    ))
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })
    table.insert(group, neo_button{
        text = "Ajustes",
        width = content_w,
        show_parent = self,
        padding = Tokens.button_padding_sm,
        font_size = Tokens.button_font_size_sm,
        callback = function()
            if self.on_open_settings then self.on_open_settings() end
        end,
    })

    table.insert(group, VerticalSpan:new{ width = Tokens.space_md })
    local stats = string.format(
        "Historial: %d · Colecciones: %d",
        self.data.history_count or 0,
        self.data.collection_count or 0
    )
    table.insert(group, text_widget(stats, Tokens.font_meta, false, content_w))

    table.insert(group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(group, LineWidget:new{
        dimen = Geom:new{ w = content_w, h = Tokens.border },
        background = Tokens.fg,
        style = "solid",
    })
    table.insert(group, VerticalSpan:new{ width = Tokens.space_sm })
    table.insert(group, text_widget(
        string.format("NeoReader %s · %dx%d", Tokens.version, screen_w, screen_h),
        Tokens.font_meta, false, content_w))

    return FrameContainer:new{
        width = screen_w,
        height = screen_h,
        margin = 0,
        bordersize = 0,
        padding = Tokens.margin,
        background = Tokens.bg,
        group,
    }
end

return Home
