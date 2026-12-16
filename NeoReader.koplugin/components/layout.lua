-- Shared NeoReader layout helpers. Keeps screens visually consistent and avoids
-- reimplementing KOReader primitives.

local Blitbuffer = require("ffi/blitbuffer")
local Button = require("ui/widget/button")
local Device = require("device")
local Font = require("ui/font")
local FrameContainer = require("ui/widget/container/framecontainer")
local Geom = require("ui/geometry")
local LineWidget = require("ui/widget/linewidget")
local TextWidget = require("ui/widget/textwidget")
local VerticalGroup = require("ui/widget/verticalgroup")
local VerticalSpan = require("ui/widget/verticalspan")

local Tokens = require("theme/tokens")

local Screen = Device.screen

local Layout = {}

function Layout.text(text, size, bold, max_width)
    return TextWidget:new{
        text = tostring(text),
        face = Font:getFace("cfont", size),
        bold = bold or false,
        padding = 0,
        fgcolor = Tokens.fg,
        max_width = max_width,
    }
end

function Layout.button(label, width, callback, opts)
    opts = opts or {}
    return Button:new{
        text = label,
        width = width,
        callback = callback,
        show_parent = opts.show_parent,
        bordersize = Tokens.border_thick,
        padding = opts.padding or Tokens.button_padding,
        text_font_face = "cfont",
        text_font_size = opts.font_size or Tokens.button_font_size,
        text_font_bold = true,
        align = "center",
    }
end

function Layout.line(width, height)
    return LineWidget:new{
        dimen = Geom:new{ w = width, h = height or Tokens.border_thick },
        background = Tokens.fg,
        style = "solid",
    }
end

function Layout.card(width, padding, child)
    return FrameContainer:new{
        width = width,
        padding = padding or Tokens.card_padding,
        margin = 0,
        bordersize = Tokens.border,
        color = Tokens.fg,
        background = Tokens.bg,
        child,
    }
end

function Layout.screen(child, margin)
    local screen_w, screen_h = Screen:getWidth(), Screen:getHeight()
    return FrameContainer:new{
        width = screen_w,
        height = screen_h,
        margin = 0,
        bordersize = 0,
        padding = margin or Tokens.margin,
        background = Tokens.bg,
        child,
    }
end

function Layout.header(group, width, title, subtitle)
    table.insert(group, VerticalSpan:new{ width = Tokens.space_lg })
    table.insert(group, Layout.text(title, Tokens.font_title, true, width))
    if subtitle and subtitle ~= "" then
        table.insert(group, VerticalSpan:new{ width = Tokens.space_xs })
        table.insert(group, Layout.text(subtitle, Tokens.font_body, false, width))
    end
    table.insert(group, VerticalSpan:new{ width = Tokens.space_md })
    table.insert(group, Layout.line(width, Tokens.border_thick))
end

function Layout.vertical(align)
    return VerticalGroup:new{ align = align or "left" }
end

function Layout.span(height)
    return VerticalSpan:new{ width = height }
end

function Layout.empty()
    return VerticalGroup:new{ align = "left" }
end

return Layout
